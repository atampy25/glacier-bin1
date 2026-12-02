#[cfg(all(feature = "TEMP", feature = "TBLU"))]
pub mod conversion;

macro_rules! implement_trait {
	($ty:ty, $res_ty:literal) => {
		#[allow(non_local_definitions)]
		impl crate::Bin1Resource for $ty {
			fn resource_type(&self) -> glacier_commons::metadata::ResourceType {
				glacier_commons::resource_type!($res_ty)
			}

			fn serialize(&self) -> Result<Vec<u8>, crate::ser::SerializeError> {
				crate::ser::Bin1Serializer::new().serialize(self)
			}

			fn to_json(&self) -> Result<Vec<u8>, serde_json::Error> {
				serde_json::to_vec(self)
			}
		}
	};
}

macro_rules! implement {
	($ty:ty, $res_ty:literal, $feature:literal) => {
		#[cfg(feature = $feature)]
		{
			implement_trait!($ty, $res_ty);

			crate::Bin1ResourceDefinition {
				type_id: std::any::TypeId::of::<$ty>(),
				resource_type: glacier_commons::resource_type!($res_ty),
				shape: Some(<$ty as facet::Facet>::SHAPE),
				deserialize: |data| {
					let mut de = crate::de::Bin1Deserializer::new(data);
					de.init()?;
					Ok(Box::new(<$ty as crate::de::Bin1Deserialize>::read(&mut de)?) as Box<dyn crate::Bin1Resource>)
				},
				from_json: |data| {
					let obj = serde_json::from_slice::<$ty>(data)?;
					Ok(Box::new(obj) as Box<dyn crate::Bin1Resource>)
				}
			}
		}
	};

	($ty:ty, $res_ty:literal, $feature:literal, true, false) => {
		#[cfg(feature = $feature)]
		{
			implement_trait!($ty, $res_ty);

			crate::Bin1ResourceDefinition {
				type_id: std::any::TypeId::of::<$ty>(),
				resource_type: glacier_commons::resource_type!($res_ty),
				shape: None,
				deserialize: |data| {
					let mut de = crate::de::Bin1Deserializer::new(data);
					de.init()?;
					Ok(Box::new(<$ty as crate::de::Bin1Deserialize>::read(&mut de)?) as Box<dyn crate::Bin1Resource>)
				},
				from_json: |data| {
					let obj = serde_json::from_slice::<$ty>(data)?;
					Ok(Box::new(obj) as Box<dyn crate::Bin1Resource>)
				}
			}
		}
	};

	($ty:ty, $res_ty:literal, $feature:literal, false, false) => {
		#[cfg(feature = $feature)]
		crate::Bin1ResourceDefinition {
			type_id: std::any::TypeId::of::<$ty>(),
			resource_type: glacier_commons::resource_type!($res_ty),
			shape: Some(<$ty as facet::Facet>::SHAPE),
			deserialize: |data| {
				let mut de = crate::de::Bin1Deserializer::new(data);
				de.init()?;
				Ok(Box::new(<$ty as crate::de::Bin1Deserialize>::read(&mut de)?) as Box<dyn crate::Bin1Resource>)
			},
			from_json: |data| {
				let obj = serde_json::from_slice::<$ty>(data)?;
				Ok(Box::new(obj) as Box<dyn crate::Bin1Resource>)
			}
		}
	};
}

#[cfg(feature = "BMSK")]
implement_trait!(Vec<u32>, "BMSK");

#[cfg(feature = "ORES")]
implement_trait!(ecow::EcoString, "ORES");

#[cfg(feature = "h1")]
pub mod h1 {
	pub use glacier_bin1_h1::*;

	pub static RESOURCES: &[crate::Bin1ResourceDefinition] = &[
		implement!(STemplateEntity, "TEMP", "TEMP"),
		implement!(STemplateEntityBlueprint, "TBLU", "TBLU"),
		implement!(SReasoningGrid, "AIRG", "AIRG"),
		implement!(Vec<SPackedAnimSetEntry>, "ASVA", "ASVA"),
		implement!(ZAMDTake, "ATMD", "ATMD"),
		implement!(Vec<u32>, "BMSK", "BMSK", false, false),
		implement!(SVideoDatabaseData, "VIDB", "VIDB"),
		implement!(SControlTypeInfo, "UICB", "UICB"),
		implement!(SCppEntityBlueprint, "CBLU", "CBLU"),
		implement!(SCppEntity, "CPPT", "CPPT"),
		implement!(SCrowdMapData, "CRMD", "CRMD"),
		implement!(SAudioSwitchGroupData, "WSWB", "WSWB"),
		implement!(SAudioSwitchGroupData, "DSWB", "WSWB"),
		implement!(SGFxMovieResource, "GFXF", "GFXF"),
		implement!(SResourceIndex, "GIDX", "GIDX"),
		implement!(SAudioStateGroupData, "WSGB", "WSGB"),
		implement!(SEnumType, "ENUM", "ENUM"),
		implement!(Vec<SBlobsConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SContractConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SEnvironmentConfigResource>, "ORES", "ORES"),
		implement!(SBehaviorTreeInfo, "AIBB", "AIBB"),
		implement!(ecow::EcoString, "ORES", "ORES", true, false)
	];
}

#[cfg(feature = "h2")]
pub mod h2 {
	pub use glacier_bin1_h2::*;

	pub static RESOURCES: &[crate::Bin1ResourceDefinition] = &[
		implement!(STemplateEntityFactory, "TEMP", "TEMP"),
		implement!(STemplateEntityBlueprint, "TBLU", "TBLU"),
		implement!(SReasoningGrid, "AIRG", "AIRG"),
		implement!(Vec<SPackedAnimSetEntry>, "ASVA", "ASVA"),
		implement!(ZAMDTake, "ATMD", "ATMD"),
		implement!(Vec<u32>, "BMSK", "BMSK", false, false),
		implement!(SVideoDatabaseData, "VIDB", "VIDB"),
		implement!(SControlTypeInfo, "UICB", "UICB"),
		implement!(SCppEntityBlueprint, "CBLU", "CBLU"),
		implement!(SCppEntity, "CPPT", "CPPT"),
		implement!(SCrowdMapData, "CRMD", "CRMD"),
		implement!(SAudioSwitchGroupData, "WSWB", "WSWB"),
		implement!(SAudioSwitchGroupData, "DSWB", "WSWB"),
		implement!(SGFxMovieResource, "GFXF", "GFXF"),
		implement!(SResourceIndex, "GIDX", "GIDX"),
		implement!(SAudioStateGroupData, "WSGB", "WSGB"),
		implement!(SExtendedCppEntityBlueprint, "ECPB", "ECPB"),
		implement!(SEnumType, "ENUM", "ENUM"),
		implement!(Vec<SBlobsConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SContractConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SEnvironmentConfigResource>, "ORES", "ORES"),
		implement!(SBehaviorTreeInfo, "AIBB", "AIBB"),
		implement!(ecow::EcoString, "ORES", "ORES", true, false)
	];
}

#[cfg(feature = "h3")]
pub mod h3 {
	pub use glacier_bin1_h3::*;

	pub static RESOURCES: &[crate::Bin1ResourceDefinition] = &[
		implement!(STemplateEntityFactory, "TEMP", "TEMP"),
		implement!(STemplateEntityBlueprint, "TBLU", "TBLU"),
		implement!(SReasoningGrid, "AIRG", "AIRG"),
		implement!(Vec<SPackedAnimSetEntry>, "ASVA", "ASVA"),
		implement!(ZAMDTake, "ATMD", "ATMD"),
		implement!(Vec<u32>, "BMSK", "BMSK", false, false),
		implement!(SVideoDatabaseData, "VIDB", "VIDB"),
		implement!(SControlTypeInfo, "UICB", "UICB"),
		implement!(SCppEntityBlueprint, "CBLU", "CBLU"),
		implement!(SCppEntity, "CPPT", "CPPT"),
		implement!(SCrowdMapData, "CRMD", "CRMD"),
		implement!(SAudioSwitchGroupData, "WSWB", "WSWB"),
		implement!(SAudioSwitchGroupData, "DSWB", "WSWB"),
		implement!(SGFxMovieResource, "GFXF", "GFXF"),
		implement!(SResourceIndex, "GIDX", "GIDX"),
		implement!(SVoxelSpaceData, "VOXL", "VOXL"),
		implement!(SAudioStateGroupData, "WSGB", "WSGB"),
		implement!(SExtendedCppEntityBlueprint, "ECPB", "ECPB"),
		implement!(SEnumType, "ENUM", "ENUM"),
		implement!(SActivities, "ORES", "ORES"),
		implement!(Vec<SBlobsConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SContractConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SEnvironmentConfigResource>, "ORES", "ORES"),
		implement!(SBehaviorTreeInfo, "AIBB", "AIBB"),
		implement!(ecow::EcoString, "ORES", "ORES", true, false)
	];
}

#[cfg(feature = "fl")]
pub mod fl {
	pub use glacier_bin1_fl::*;

	pub static RESOURCES: &[crate::Bin1ResourceDefinition] = &[
		implement!(Vec<u32>, "BMSK", "BMSK", false, false),
		implement!(SCppEntityBlueprint, "CBLU", "CBLU"),
		implement!(SColorPalette, "CLRP", "CLRP"),
		implement!(SCppEntity, "CPPT", "CPPT"),
		implement!(SCrowdMapData, "CRMD", "CRMD"),
		implement!(SExtendedCppEntityBlueprint, "ECPB", "ECPB"),
		implement!(SEnumType, "ENUM", "ENUM"),
		implement!(SGFxAtlas, "GFXA", "GFXA"),
		implement!(SGFxMovieResource, "GFXF", "GFXF"),
		implement!(SResourceIndex, "GIDX", "GIDX"),
		implement!(SSerializedKeyword, "KWOR", "KWOR"),
		implement!(STemplateEntityBlueprint, "TBLU", "TBLU"),
		implement!(STerrainResource, "TDAT", "TDAT"),
		implement!(STerrainDataPackage, "TDPK", "TDPK"),
		implement!(STemplateEntity, "TEMP", "TEMP"),
		implement!(SControlTypeInfo, "UICB", "UICB"),
		implement!(Vec<SAudioEventMetadata>, "WEMD", "WEMD"),
		implement!(SAudioStateGroupData, "WSGB", "WSGB"),
		implement!(SAudioSwitchGroupData, "WSWB", "WSWB"),
		implement!(SAudioSwitchGroupData, "DSWB", "WSWB"),
		implement!(SActivities, "ORES", "ORES"),
		implement!(Vec<SBlobsConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SContractConfigResourceEntry>, "ORES", "ORES"),
		implement!(Vec<SEnvironmentConfigResource>, "ORES", "ORES"),
		implement!(ecow::EcoString, "ORES", "ORES", true, false)
	];
}
