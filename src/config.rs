use tokio::sync::OnceCell;

use anyhow::{Context, Result};

#[derive(Debug)]
pub(crate) struct Config {
    pub(crate) port: u16,
    pub(crate) cache_dir: String,
}

static CONFIG: OnceCell<Config> = OnceCell::const_new();

impl Config {
    pub(crate) fn load() -> Result<()> {
        let config = Config {
            port: var("ONEMOREBEER_UI_PORT")?
                .parse()
                .context("failed to parse env var ONEMOREBEER_UI_PORT")?,
            cache_dir: var("ONEMOREBEER_UI_CACHE_DIR")?,
        };
        log::info!("Running with config {:?}", config);

        CONFIG.set(config).context("Config has already been loaded")
    }

    pub(crate) fn global() -> &'static Config {
        CONFIG.get().expect("Config is not loaded")
    }
}

fn var(name: &str) -> Result<String> {
    std::env::var(name).with_context(|| format!("failed to read env var {name}"))
}
