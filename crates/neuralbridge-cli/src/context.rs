use std::path::Path;

use neuralbridge_core::config::{ConfigStore, DataPaths, NeuralBridgeConfig};
use neuralbridge_core::error::NbError;
use neuralbridge_core::i18n::Localizer;

use crate::args::{GlobalOptions, Matches};

pub struct CliContext {
    pub paths: DataPaths,
    pub config: NeuralBridgeConfig,
    pub config_store: ConfigStore,
    pub localizer: Localizer,
    pub global: GlobalOptions,
}

impl CliContext {
    pub fn from_matches(matches: &Matches) -> Result<Self, NbError> {
        let data_dir = matches.global.data_dir.as_deref().map(Path::new);
        let paths = DataPaths::resolve(data_dir)?;
        let config_store = ConfigStore::new(paths.clone());
        let config = config_store.load()?;

        let requested_language = matches
            .global
            .lang
            .clone()
            .unwrap_or_else(|| config.language.clone());
        let localizer = Localizer::new(Some(&requested_language));

        Ok(Self {
            paths,
            config,
            config_store,
            localizer,
            global: matches.global.clone(),
        })
    }

    pub fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.global.timeout_secs.unwrap_or(30))
    }

    pub fn command_name(&self, matches: &Matches) -> String {
        matches.command_path.join(" ")
    }
}
