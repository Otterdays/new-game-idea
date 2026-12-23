// [TRACE: ARCHITECTURE.md]

use std::env;
use std::fmt;
use std::str::FromStr;

// Fallback defaults mirror .env.example so the server boots cleanly before .env is copied.
const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 9001;
const DEFAULT_TICK_RATE_HZ: u16 = 20;
const DEFAULT_MOVE_SPEED_MPS: f32 = 7.0;
const DEFAULT_WORLD_HALF_EXTENT: f32 = 40.0;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub tick_rate_hz: u16,
    pub move_speed_mps: f32,
    pub world_half_extent: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    message: String,
}

impl ConfigError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();

        let host = env::var("GAME_SERVER_HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());
        let port = parse_or_default("GAME_SERVER_PORT", DEFAULT_PORT)?;
        let tick_rate_hz = parse_or_default("TICK_RATE_HZ", DEFAULT_TICK_RATE_HZ)?;
        let move_speed_mps = parse_or_default("MOVE_SPEED_MPS", DEFAULT_MOVE_SPEED_MPS)?;
        let world_half_extent = parse_or_default("WORLD_HALF_EXTENT", DEFAULT_WORLD_HALF_EXTENT)?;

        if tick_rate_hz == 0 {
            return Err(ConfigError::new("TICK_RATE_HZ must be greater than 0"));
        }
        if !move_speed_mps.is_finite() || move_speed_mps <= 0.0 {
            return Err(ConfigError::new("MOVE_SPEED_MPS must be finite and > 0"));
        }
        if !world_half_extent.is_finite() || world_half_extent <= 0.0 {
            return Err(ConfigError::new("WORLD_HALF_EXTENT must be finite and > 0"));
        }

        Ok(Self {
            host,
            port,
            tick_rate_hz,
            move_speed_mps,
            world_half_extent,
        })
    }

    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

fn parse_or_default<T>(key: &str, default: T) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: fmt::Display,
{
    match env::var(key) {
        Ok(raw) => raw
            .parse::<T>()
            .map_err(|err| ConfigError::new(format!("invalid {key}='{raw}': {err}"))),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(env::VarError::NotUnicode(_)) => {
            Err(ConfigError::new(format!("{key} is not valid UTF-8")))
        }
    }
}
