#[cfg(all(feature = "TEMP", feature = "TBLU"))]
pub mod conversion;

#[cfg(feature = "glacier-commons")]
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

#[cfg(feature = "glacier-commons")]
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

#[cfg(feature = "glacier-commons")]
#[cfg(feature = "BMSK")]
implement_trait!(Vec<u32>, "BMSK");

#[cfg(feature = "glacier-commons")]
#[cfg(feature = "ORES")]
implement_trait!(ecow::EcoString, "ORES");

#[cfg(feature = "h1")]
pub mod h1 {
	pub use glacier_bin1_h1::*;

	#[cfg(feature = "glacier-commons")]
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

	#[cfg(feature = "TEMP")]
	pub type TEMP = STemplateEntity;
	#[cfg(feature = "TBLU")]
	pub type TBLU = STemplateEntityBlueprint;
	#[cfg(feature = "AIRG")]
	pub type AIRG = SReasoningGrid;
	#[cfg(feature = "ASVA")]
	pub type ASVA = Vec<SPackedAnimSetEntry>;
	#[cfg(feature = "ATMD")]
	pub type ATMD = ZAMDTake;
	#[cfg(feature = "BMSK")]
	pub type BMSK = Vec<u32>;
	#[cfg(feature = "VIDB")]
	pub type VIDB = SVideoDatabaseData;
	#[cfg(feature = "UICB")]
	pub type UICB = SControlTypeInfo;
	#[cfg(feature = "CBLU")]
	pub type CBLU = SCppEntityBlueprint;
	#[cfg(feature = "CPPT")]
	pub type CPPT = SCppEntity;
	#[cfg(feature = "CRMD")]
	pub type CRMD = SCrowdMapData;
	#[cfg(feature = "WSWB")]
	pub type WSWB = SAudioSwitchGroupData;
	#[cfg(feature = "WSWB")]
	pub type DSWB = SAudioSwitchGroupData;
	#[cfg(feature = "GFXF")]
	pub type GFXF = SGFxMovieResource;
	#[cfg(feature = "GIDX")]
	pub type GIDX = SResourceIndex;
	#[cfg(feature = "WSGB")]
	pub type WSGB = SAudioStateGroupData;
	#[cfg(feature = "ENUM")]
	pub type ENUM = SEnumType;
	#[cfg(feature = "AIBB")]
	pub type AIBB = SBehaviorTreeInfo;
}

#[cfg(feature = "h2")]
pub mod h2 {
	pub use glacier_bin1_h2::*;

	#[cfg(feature = "glacier-commons")]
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

	#[cfg(feature = "TEMP")]
	pub type TEMP = STemplateEntityFactory;
	#[cfg(feature = "TBLU")]
	pub type TBLU = STemplateEntityBlueprint;
	#[cfg(feature = "AIRG")]
	pub type AIRG = SReasoningGrid;
	#[cfg(feature = "ASVA")]
	pub type ASVA = Vec<SPackedAnimSetEntry>;
	#[cfg(feature = "ATMD")]
	pub type ATMD = ZAMDTake;
	#[cfg(feature = "BMSK")]
	pub type BMSK = Vec<u32>;
	#[cfg(feature = "VIDB")]
	pub type VIDB = SVideoDatabaseData;
	#[cfg(feature = "UICB")]
	pub type UICB = SControlTypeInfo;
	#[cfg(feature = "CBLU")]
	pub type CBLU = SCppEntityBlueprint;
	#[cfg(feature = "CPPT")]
	pub type CPPT = SCppEntity;
	#[cfg(feature = "CRMD")]
	pub type CRMD = SCrowdMapData;
	#[cfg(feature = "WSWB")]
	pub type WSWB = SAudioSwitchGroupData;
	#[cfg(feature = "WSWB")]
	pub type DSWB = SAudioSwitchGroupData;
	#[cfg(feature = "GFXF")]
	pub type GFXF = SGFxMovieResource;
	#[cfg(feature = "GIDX")]
	pub type GIDX = SResourceIndex;
	#[cfg(feature = "WSGB")]
	pub type WSGB = SAudioStateGroupData;
	#[cfg(feature = "ECPB")]
	pub type ECPB = SExtendedCppEntityBlueprint;
	#[cfg(feature = "ENUM")]
	pub type ENUM = SEnumType;
	#[cfg(feature = "AIBB")]
	pub type AIBB = SBehaviorTreeInfo;
}

#[cfg(feature = "h3")]
pub mod h3 {
	pub use glacier_bin1_h3::*;

	#[cfg(feature = "glacier-commons")]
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

	#[cfg(feature = "TEMP")]
	pub type TEMP = STemplateEntityFactory;
	#[cfg(feature = "TBLU")]
	pub type TBLU = STemplateEntityBlueprint;
	#[cfg(feature = "AIRG")]
	pub type AIRG = SReasoningGrid;
	#[cfg(feature = "ASVA")]
	pub type ASVA = Vec<SPackedAnimSetEntry>;
	#[cfg(feature = "ATMD")]
	pub type ATMD = ZAMDTake;
	#[cfg(feature = "BMSK")]
	pub type BMSK = Vec<u32>;
	#[cfg(feature = "VIDB")]
	pub type VIDB = SVideoDatabaseData;
	#[cfg(feature = "UICB")]
	pub type UICB = SControlTypeInfo;
	#[cfg(feature = "CBLU")]
	pub type CBLU = SCppEntityBlueprint;
	#[cfg(feature = "CPPT")]
	pub type CPPT = SCppEntity;
	#[cfg(feature = "CRMD")]
	pub type CRMD = SCrowdMapData;
	#[cfg(feature = "WSWB")]
	pub type WSWB = SAudioSwitchGroupData;
	#[cfg(feature = "WSWB")]
	pub type DSWB = SAudioSwitchGroupData;
	#[cfg(feature = "GFXF")]
	pub type GFXF = SGFxMovieResource;
	#[cfg(feature = "GIDX")]
	pub type GIDX = SResourceIndex;
	#[cfg(feature = "VOXL")]
	pub type VOXL = SVoxelSpaceData;
	#[cfg(feature = "WSGB")]
	pub type WSGB = SAudioStateGroupData;
	#[cfg(feature = "ECPB")]
	pub type ECPB = SExtendedCppEntityBlueprint;
	#[cfg(feature = "ENUM")]
	pub type ENUM = SEnumType;
	#[cfg(feature = "AIBB")]
	pub type AIBB = SBehaviorTreeInfo;
}

#[cfg(feature = "fl")]
pub mod fl {
	pub use glacier_bin1_fl::*;

	#[cfg(feature = "glacier-commons")]
	pub static RESOURCES: &[crate::Bin1ResourceDefinition] = &[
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
		implement!(STemplateEntityFactory, "TEMP", "TEMP"),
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

	#[cfg(feature = "CBLU")]
	pub type CBLU = SCppEntityBlueprint;
	#[cfg(feature = "CLRP")]
	pub type CLRP = SColorPalette;
	#[cfg(feature = "CPPT")]
	pub type CPPT = SCppEntity;
	#[cfg(feature = "CRMD")]
	pub type CRMD = SCrowdMapData;
	#[cfg(feature = "ECPB")]
	pub type ECPB = SExtendedCppEntityBlueprint;
	#[cfg(feature = "ENUM")]
	pub type ENUM = SEnumType;
	#[cfg(feature = "GFXA")]
	pub type GFXA = SGFxAtlas;
	#[cfg(feature = "GFXF")]
	pub type GFXF = SGFxMovieResource;
	#[cfg(feature = "GIDX")]
	pub type GIDX = SResourceIndex;
	#[cfg(feature = "KWOR")]
	pub type KWOR = SSerializedKeyword;
	#[cfg(feature = "TBLU")]
	pub type TBLU = STemplateEntityBlueprint;
	#[cfg(feature = "TDAT")]
	pub type TDAT = STerrainResource;
	#[cfg(feature = "TDPK")]
	pub type TDPK = STerrainDataPackage;
	#[cfg(feature = "TEMP")]
	pub type TEMP = STemplateEntityFactory;
	#[cfg(feature = "UICB")]
	pub type UICB = SControlTypeInfo;
	#[cfg(feature = "WEMD")]
	pub type WEMD = Vec<SAudioEventMetadata>;
	#[cfg(feature = "WSGB")]
	pub type WSGB = SAudioStateGroupData;
	#[cfg(feature = "WSWB")]
	pub type WSWB = SAudioSwitchGroupData;
	#[cfg(feature = "WSWB")]
	pub type DSWB = SAudioSwitchGroupData;
}
