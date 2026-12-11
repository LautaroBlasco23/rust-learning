pub struct Config {
    pub host: String,
    pub port: u16,
    pub debug: bool,
}

pub fn default_config() -> Config {
    Config {
        host: "localhost".to_string(),
        port: 8080,
        debug: false,
    }
}

pub fn with_port(base: Config, port: u16) -> Config {
    Config { port, ..base }
}
