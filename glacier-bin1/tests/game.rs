#![cfg(feature = "glacier-commons")]

use std::{
	collections::HashMap,
	fs,
	sync::atomic::{AtomicUsize, Ordering}
};

use glacier_bin1::Bin1ResourceDefinition;
use glacier_commons::{game::GlacierGame, game_detection::GameInstall};
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use rpkg_rs::resource::{
	partition_manager::{PartitionManager, PartitionManagerPar},
	pdefs::{
		GamePaths, PackageDefinitionParser, PackageDefinitionSource, bond_parser::BondParser,
		h2016_parser::H2016Parser, hm2_parser::HM2Parser, hm3_parser::HM3Parser
	}
};

#[static_init::dynamic]
static GAMES: Vec<GameInstall> = glacier_commons::game_detection::detect_installs()
	.expect("Couldn't detect game installs")
	.into_iter()
	.filter(|x| {
		[
			#[cfg(feature = "h1")]
			GlacierGame::H1,
			#[cfg(feature = "h2")]
			GlacierGame::H2,
			#[cfg(feature = "h3")]
			GlacierGame::H3,
			#[cfg(feature = "fl")]
			GlacierGame::FL
		]
		.contains(&x.version)
	})
	.collect();

#[static_init::dynamic]
static BIN1_RESOURCES: HashMap<GlacierGame, &'static [Bin1ResourceDefinition]> = {
	let mut resources = HashMap::new();
	#[cfg(feature = "h1")]
	resources.insert(GlacierGame::H1, glacier_bin1::game::h1::RESOURCES);
	#[cfg(feature = "h2")]
	resources.insert(GlacierGame::H2, glacier_bin1::game::h2::RESOURCES);
	#[cfg(feature = "h3")]
	resources.insert(GlacierGame::H3, glacier_bin1::game::h3::RESOURCES);
	#[cfg(feature = "fl")]
	resources.insert(GlacierGame::FL, glacier_bin1::game::fl::RESOURCES);
	resources
};

#[test]
fn roundtrip_all_resources() {
	for game in GAMES.iter() {
		println!("Testing against {} at {}", game.version, game.path.display());

		let game_paths: GamePaths =
			GamePaths::from_retail_directory(game.path.to_owned(), rpkg_rs::GlacierGame::from(game.version).into())
				.expect("Couldn't find game paths");

		let mut game_files = PartitionManager::new(game_paths.runtime_path.to_owned(), game.version.into(), &{
			let pdef = fs::read(game_paths.runtime_path.join("packagedefinition.txt"))
				.expect("Couldn't read packagedefinition");

			let mut partitions = match game.version {
				GlacierGame::H1 => H2016Parser::parse(&pdef),
				GlacierGame::H2 => HM2Parser::parse(&pdef),
				GlacierGame::H3 => HM3Parser::parse(&pdef),
				GlacierGame::FL => BondParser::parse(&pdef)
			}
			.unwrap();

			for partition in &mut partitions {
				partition.set_max_patch_level(9);
			}

			partitions.retain(|x| !x.name.as_deref().is_some_and(|x| x.starts_with("smfpart")));

			PackageDefinitionSource::Custom(partitions)
		})
		.expect("Couldn't create partition manager");

		game_files
			.mount_partitions_par(|_, _| {})
			.expect("Couldn't load game files");

		for partition in &game_files.partitions {
			let resources = partition.latest_resources();
			let total = resources.len();
			let progress = AtomicUsize::new(0);

			let partition_name = partition
				.partition_info()
				.name
				.to_owned()
				.unwrap_or_else(|| partition.partition_info().id.to_string());

			println!("Testing partition {partition_name}: 0/{total}");
			resources.into_par_iter().for_each(|(info, _)| {
				let Some(def) = BIN1_RESOURCES
					.get(&game.version)
					.iter()
					.copied()
					.copied()
					.flatten()
					.find(|x| x.resource_type != "ORES" && x.resource_type == info.data_type())
				else {
					let progress = progress.fetch_add(1, Ordering::Relaxed) + 1;
					if progress.is_multiple_of(total / 10) {
						println!("Testing partition {partition_name}: {progress}/{total}");
					}
					return;
				};

				let data = partition
					.read_resource(info.rrid())
					.unwrap_or_else(|e| panic!("Couldn't read resource {}: {e}", info.rrid().to_hex_string()));

				let initial_size = data.len();

				let data = (def.deserialize)(&data)
					.unwrap_or_else(|e| {
						panic!(
							"Couldn't deserialize original data for {}.{} in {partition_name}: {e}",
							info.rrid().to_hex_string(),
							info.data_type()
						)
					})
					.serialize()
					.unwrap_or_else(|e| {
						panic!(
							"Couldn't serialize deserialized resource for {}.{} in {partition_name}: {e}",
							info.rrid().to_hex_string(),
							info.data_type()
						)
					});

				if data.len() > initial_size {
					println!(
						"Roundtripped data is larger for resource {}.{} in partition {partition_name}",
						info.rrid(),
						info.data_type()
					);
				}

				let second_data = (def.deserialize)(&data)
					.unwrap_or_else(|e| {
						panic!(
							"Couldn't deserialize roundtripped data for {}.{} in {partition_name}: {e}",
							info.rrid().to_hex_string(),
							info.data_type()
						)
					})
					.serialize()
					.unwrap_or_else(|e| {
						panic!(
							"Couldn't serialize deserialized resource for {}.{} in {partition_name}: {e}",
							info.rrid().to_hex_string(),
							info.data_type()
						)
					});

				assert!(
					data == second_data,
					"Second roundtrip doesn't match first for resource {}.{} in partition {partition_name}",
					info.rrid(),
					info.data_type()
				);

				let progress = progress.fetch_add(1, Ordering::Relaxed) + 1;
				if progress.is_multiple_of(total / 10) {
					println!("Testing partition {partition_name}: {progress}/{total}");
				}
			});
		}
	}
}
