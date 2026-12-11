use std::collections::VecDeque;

use codegen::Scope;
use inflector::Inflector;
use lazy_regex::{regex_captures, regex_is_match, regex_replace};
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
struct Enum {
	name: String,
	size: usize,
	values: Vec<Variant>
}

#[derive(Serialize, Deserialize, Clone)]
struct Variant {
	name: String,
	value: i64
}

#[derive(Serialize, Deserialize, Clone)]
struct Struct {
	name: String,
	alignment: Option<usize>,
	fields: Vec<Field>
}

#[derive(Serialize, Deserialize, Clone)]
struct Field {
	name: String,

	#[serde(rename = "type")]
	ty: Option<String>,

	#[serde(rename = "padEnd")]
	pad_end: Option<usize>
}

#[derive(Serialize, Deserialize, Clone)]
struct Types {
	structs: Vec<Struct>,
	enums: Vec<Enum>
}

#[derive(Serialize, Deserialize, Clone)]
struct RustEnum {
	type_id: String,
	rust_name: String,
	size: usize,
	values: Vec<RustVariant>
}

#[derive(Serialize, Deserialize, Clone)]
struct RustVariant {
	variant_name: String,
	rust_name: String,
	value: i64
}

#[derive(Serialize, Deserialize, Clone)]
struct RustStruct {
	type_id: String,
	rust_name: String,
	alignment: Option<usize>,
	fields: Vec<RustField>
}

#[derive(Serialize, Deserialize, Clone)]
struct RustField {
	field_name: String,
	rust_name: String,

	#[serde(rename = "type")]
	ty: String,

	pad_end: Option<usize>
}

#[derive(Serialize, Deserialize, Clone)]
struct RustTypes {
	structs: Vec<RustStruct>,
	enums: Vec<RustEnum>
}

fn process_types(types: Types) -> RustTypes {
	RustTypes {
		structs: types
			.structs
			.into_par_iter()
			.filter_map(|s| {
				Some(RustStruct {
					rust_name: s.name.replace('.', "_"),
					alignment: if s.name == "ZGuid" { Some(4) } else { s.alignment },
					fields: s
						.fields
						.into_iter()
						.map(|f| {
							Some(RustField {
								rust_name: if f.name == "m_nNeighbourBits" {
									"n_neighbour_bits".into()
								} else {
									let field_name = &f.name;

									let field_name = if (field_name.len() != 2 && !regex_is_match!(r"m\d+", field_name))
										|| field_name.chars().next().unwrap().is_uppercase()
									{
										field_name.to_snake_case()
									} else {
										field_name.into()
									};

									let field_name = if let Some((start, rest)) = field_name.split_once('_')
										&& start.len() == 1
										&& !["x", "y", "z"].contains(&start)
										&& !rest.is_empty()
									{
										rest.into()
									} else {
										field_name
									};

									let field_name = if let Some((start, rest)) = field_name.split_once('_')
										&& start.len() == 1
										&& !["x", "y", "z"].contains(&start)
										&& !rest.is_empty()
									{
										rest.into()
									} else {
										field_name
									};

									let field_name = match field_name.as_str() {
										"type" => "r#type",
										"ref" => "reference",
										"move" => "r#move",
										x => x
									};

									field_name.replace("_i_d", "_id")
								},
								ty: if s.name == "SVoxelSpaceDataHeader" && f.name == "aReserved" {
									"[u8; 8]".into()
								} else {
									fn process_type_name(
										struct_name: &str,
										field_name: &str,
										type_name: &str
									) -> String {
										match type_name {
											"int8" => "i8".into(),
											"int16" => "i16".into(),
											"int32" => "i32".into(),
											"int64" => "i64".into(),

											"char" | "uint8" => "u8".into(),
											"uint16" => "u16".into(),
											"uint32" => "u32".into(),
											"uint64" => "u64".into(),

											"float32" => "f32".into(),
											"float64" => "f64".into(),

											"bool" => "bool".into(),

											"ZString" => "EcoString".into(),

											"ZResourcePtr" => "TResourcePtr".into(),
											x if x.starts_with("TResourcePtr<") => "TResourcePtr".into(),
											"TResourcePtr" if struct_name == "ZEditorEnumValue" => {
												"ZRuntimeResourceID".into()
											}

											x if x.starts_with("TArray<") => format!(
												"Vec<{}>",
												process_type_name(
													struct_name,
													field_name,
													&x["TArray<".len()..]
														.chars()
														.rev()
														.skip(1)
														.collect::<Vec<_>>()
														.into_iter()
														.rev()
														.collect::<String>()
												)
											),

											x if x.starts_with("TFixedArray<") => format!(
												"[{}; {}]",
												process_type_name(
													struct_name,
													field_name,
													regex_captures!(r"TFixedArray<(.*), *(.*)>", x).unwrap().1
												),
												regex_captures!(r"TFixedArray<(.*), *(.*)>", x)
													.unwrap()
													.2
													.parse::<usize>()
													.unwrap()
											),

											x if x.starts_with("TPair<") => format!(
												"({}, {})",
												process_type_name(
													struct_name,
													field_name,
													regex_captures!(r"TPair<(.*), *(.*)>", x).unwrap().1
												),
												process_type_name(
													struct_name,
													field_name,
													regex_captures!(r"TPair<(.*), *(.*)>", x).unwrap().2
												)
											),

											x if x.starts_with("ZHMPtrLen<") => format!(
												"ZHMPtrLen<{}>",
												process_type_name(
													struct_name,
													field_name,
													&x["ZHMPtrLen<".len()..]
														.chars()
														.rev()
														.skip(1)
														.collect::<Vec<_>>()
														.into_iter()
														.rev()
														.collect::<String>()
												)
											),

											"ZRuntimeResourceID"
												if field_name == "externalSceneRuntimeResourceIDs"
													|| [
														"SBlobsConfigResourceEntry",
														"SContractConfigResourceEntry",
														"SVideoDatabaseEntry"
													]
													.contains(&struct_name) =>
											{
												"ZRuntimeResourceIDNoFixup".into()
											}

											x => x.replace('.', "_")
										}
									}

									process_type_name(&s.name, &f.name, &f.ty?)
								},
								field_name: f.name,
								pad_end: f.pad_end
							})
						})
						.collect::<Option<_>>()?,
					type_id: s.name
				})
			})
			.collect(),
		enums: types
			.enums
			.into_par_iter()
			.map(|e| {
				let common_prefix = e
					.values
					.iter()
					.map(|v| v.name.split_once("_").map(|x| x.0))
					.collect::<Option<Vec<_>>>()
					.and_then(|prefixes| {
						let first = prefixes[0];
						if prefixes.iter().all(|x| *x == first) {
							Some(first.to_owned())
						} else {
							None
						}
					});

				RustEnum {
					rust_name: e.name.replace('.', "_"),
					type_id: e.name,
					size: e.size,
					values: e
						.values
						.into_iter()
						.map(|v| RustVariant {
							rust_name: {
								let mut name = v.name.as_str();
								if let Some(common_prefix) = &common_prefix {
									name = v.name.trim_start_matches(common_prefix).trim_start_matches('_');
								}

								if name.starts_with(|c: char| c.is_ascii_digit()) || name.to_lowercase() == "self" {
									format!(
										"_{}",
										if name.chars().all(|c| c.is_uppercase() || !c.is_ascii_alphabetic()) {
											name.to_pascal_case()
										} else {
											name.into()
										}
									)
								} else {
									if name.chars().all(|c| c.is_uppercase() || !c.is_ascii_alphabetic()) {
										name.to_pascal_case()
									} else {
										name.into()
									}
								}
							},
							variant_name: v.name,
							value: v.value
						})
						.collect()
				}
			})
			.collect()
	}
}

pub fn generate(
	no_inline_arrays: bool,
	scope: &mut Scope,
	types_json: &str,
	custom_types_json: &str,
	to_generate: &[&[&str]]
) {
	let RustTypes { mut structs, mut enums } = process_types(serde_json::from_str(types_json).unwrap());
	let RustTypes {
		structs: mut custom_structs,
		enums: mut custom_enums
	} = process_types(serde_json::from_str(custom_types_json).unwrap());
	structs.append(&mut custom_structs);
	enums.append(&mut custom_enums);

	// Special cased
	for ty in ["ZRuntimeResourceID", "SEntityTemplateProperty"] {
		if let Some(pos) = structs.iter().position(|x| x.type_id == ty) {
			structs.remove(pos);
		}
	}

	let mut struct_queue = VecDeque::new();
	let mut enum_queue = vec![];

	// Types known to be used as ZVariant
	let known_variants: Vec<String> = serde_json::from_str(include_str!("known_variants.json")).unwrap();

	for ty in to_generate.concat() {
		if let Some(pos) = structs.iter().position(|x| x.type_id == ty) {
			struct_queue.push_back((structs.remove(pos), false, true));
		}

		if ty == "enums" {
			scope.import("glacier_bin1_core::types::enums", "define_enum");
			enum_queue.append(&mut enums);
		}
	}

	while let Some((
		RustStruct {
			rust_name,
			type_id,
			fields,
			alignment,
			..
		},
		is_variant,
		is_top_level
	)) = struct_queue.pop_front()
	{
		let is_variant = is_variant || known_variants.contains(&type_id);

		for RustField { ty, .. } in &fields {
			if ty == "Vec<ZResourceIDNoFixup>" || ty == "Vec<ZRuntimeResourceIDNoFixup>" {
				scope.import("glacier_bin1_core::types::resource", "WithoutFixupVec");
			}

			let mut tys = vec![ty.trim_start_matches("Vec<").trim_end_matches(">")];
			for ty in tys.clone() {
				if ty.starts_with('(') {
					let (first, second) = ty
						.trim_start_matches('(')
						.trim_end_matches(')')
						.split_once(',')
						.unwrap();

					tys.push(first.trim());
					tys.push(second.trim());
				}
			}

			for ty in tys {
				if ty == "ZVariant" || ty == "SEntityTemplateProperty" {
					for ty in &known_variants {
						if let Some(pos) = structs.iter().position(|x| x.type_id == *ty) {
							struct_queue.push_back((structs.remove(pos), true, false));
						}
					}

					// All enums are valid ZVariants
					scope.import("glacier_bin1_core::types::enums", "define_enum");
					enum_queue.append(&mut enums);
				} else if ty == "TResourcePtr" {
					scope.import("glacier_bin1_core::types::resource", "TResourcePtr");
				} else if ty == "TypeID" {
					scope.import("glacier_bin1_core::types::variant", "TypeID");
				} else if ty.starts_with("ZHMPtrLen<") {
					scope.import("glacier_bin1_core::types::array", "ZHMPtrLen");
				} else if ty == "ZResourceIDNoFixup" || ty == "ZRuntimeResourceIDNoFixup" {
					scope.import("glacier_bin1_core::types::resource", "WithoutFixup");
				} else if let Some(pos) = structs.iter().position(|x| x.rust_name == *ty) {
					struct_queue.push_back((structs.remove(pos), is_variant, false));
				} else if let Some(pos) = enums.iter().position(|x| x.rust_name == *ty) {
					scope.import("glacier_bin1_core::types::enums", "define_enum");
					enum_queue.push(enums.remove(pos));
				}
			}
		}

		if fields.iter().any(|x| x.ty.starts_with('[')) {
			scope.import("serde_with", "serde_as");
		}

		let cls = scope
			.new_struct(&rust_name)
			.derive("Facet")
			.derive("Debug")
			.derive("Clone")
			.derive("PartialEq")
			.derive("Bin1Serialize")
			.derive("Bin1Deserialize")
			.vis("pub");

		cls.r#macro(format!(
			"#[bin1(crate = glacier_bin1_core{}{})]",
			if is_top_level && no_inline_arrays {
				", inline_arrays = false"
			} else {
				""
			},
			if let Some(alignment) = alignment {
				format!(", alignment = {alignment}")
			} else {
				"".into()
			}
		));

		if fields.iter().any(|x| x.ty.starts_with('[')) {
			cls.r#macro("#[serde_as]");
		}

		// Need to use macro instead of derive to ensure serde derives are under serde_as
		cls.r#macro("#[derive(serde::Serialize, serde::Deserialize)]");

		cls.r#macro(format!(r#"#[serde(rename = "{type_id}")]"#));
		cls.r#macro(format!(r#"#[facet(rename = "{type_id}")]"#));

		for RustField {
			rust_name,
			field_name,
			ty,
			pad_end
		} in fields.iter()
		{
			let field = cls
				.new_field(rust_name, ty.replace("NoFixup", ""))
				.vis("pub")
				.annotation(format!(r#"#[serde(rename = "{field_name}")]"#))
				.annotation(format!(r#"#[facet(rename = "{field_name}")]"#));

			if ty.starts_with('[') {
				field.annotation(format!(
					r#"#[serde_as(as = "{}")]"#,
					regex_replace!(r"\[.*; (\d+)\]", &ty, "[_; $1]")
				));
			}

			if ty == "EcoString" {
				field.annotation(r#"#[facet(opaque, proxy = String)]"#);
			} else if ty.contains("EcoString") {
				field.annotation(r#"#[facet(opaque)]"#);
			}

			if let Some((_, contained)) = regex_captures!(r"ZHMPtrLen<(.*)>", &ty) {
				field.ty = format!("Vec<{contained}>").into();
				field.annotation(format!(r#"#[bin1(as = "ZHMPtrLen::<{contained}>")]"#));
			}

			if ty == "ZResourceIDNoFixup" || ty == "ZRuntimeResourceIDNoFixup" {
				field.annotation(format!(
					r#"#[bin1(as = "WithoutFixup::<{}>")] "#,
					ty.replace("NoFixup", "")
				));
			} else if ty == "Vec<ZResourceIDNoFixup>" || ty == "Vec<ZRuntimeResourceIDNoFixup>" {
				field.annotation(format!(
					r#"#[bin1(as = "WithoutFixupVec::<{}>")] "#,
					ty.replace("NoFixup", "").replace("Vec<", "").replace('>', "")
				));
			}

			if let Some(pad_end) = pad_end {
				field.annotation(format!(r#"#[bin1(pad_end = {pad_end})]"#));
			}
		}

		if is_variant {
			scope.raw(format!(r#"submit!({rust_name}, "{type_id}");"#));
		}
	}

	for RustEnum {
		rust_name,
		type_id,
		size,
		values
	} in enum_queue
	{
		let repr_ty = match size {
			1 => "i8",
			2 => "i16",
			4 => "i32",
			8 => "i64",
			_ => panic!("Invalid size")
		};

		scope.raw(format!(
			r#"define_enum!({repr_ty}, "{type_id}", {rust_name} {{ {} }});"#,
			values
				.iter()
				.map(
					|RustVariant {
					     variant_name,
					     rust_name,
					     value
					 }| format!(r#"{rust_name} => {variant_name} = {value}"#)
				)
				.collect::<Vec<_>>()
				.join(", ")
		));
		scope.raw(format!(
			r#"submit_enum!({rust_name}, "{type_id}", &[{}]);"#,
			values
				.into_iter()
				.map(
					|RustVariant {
					     variant_name,
					     rust_name,
					     value
					 }| format!(r#"("{rust_name}", "{variant_name}", {value})"#)
				)
				.collect::<Vec<_>>()
				.join(", ")
		));
	}
}
