pub struct Config {
    pub host: String,
    pub port: u16,
    pub debug: bool,
}

pub fn default_config() -> Config {
    // TODO
    todo!()
}

pub fn with_port(base: Config, port: u16) -> Config {
    // TODO: reuse base, changing only the port
    todo!()
}
