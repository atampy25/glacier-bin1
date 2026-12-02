pub use glacier_bin1_core::de;
pub use glacier_bin1_core::ser;
pub use glacier_bin1_core::types;

pub mod game;

#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(type = std::any::type_name::<T>())))]
pub fn serialize<T: ser::Bin1Serialize>(data: &T) -> Result<Vec<u8>, ser::SerializeError> {
	ser::Bin1Serializer::new().serialize(data)
}

#[cfg_attr(feature = "tracing", tracing::instrument(skip_all, fields(type = std::any::type_name::<T>())))]
pub fn deserialize<T: de::Bin1Deserialize>(data: &[u8]) -> Result<T, de::DeserializeError> {
	let mut de = de::Bin1Deserializer::new(data);
	de.init()?;
	T::read(&mut de)
}

#[cfg(feature = "glacier-commons")]
mod commons {
	use glacier_commons::metadata::ResourceType;

	pub trait Bin1Resource {
		fn resource_type(&self) -> ResourceType;
		fn serialize(&self) -> Result<Vec<u8>, crate::ser::SerializeError>;
		fn to_json(&self) -> Result<Vec<u8>, serde_json::Error>;
	}

	pub struct Bin1ResourceDefinition {
		pub type_id: std::any::TypeId,
		pub resource_type: ResourceType,
		pub shape: Option<&'static facet::Shape>,

		pub deserialize: fn(&[u8]) -> Result<Box<dyn Bin1Resource>, crate::de::DeserializeError>,
		pub from_json: fn(&[u8]) -> Result<Box<dyn Bin1Resource>, serde_json::Error>
	}
}

#[cfg(feature = "glacier-commons")]
pub use commons::*;
