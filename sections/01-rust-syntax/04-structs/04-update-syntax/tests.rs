#[test]
fn test_default_config() {
    let c = default_config();
    assert_eq!(c.host, "localhost");
    assert_eq!(c.port, 8080);
    assert!(!c.debug);
}

#[test]
fn test_with_port_keeps_other_fields() {
    let c = with_port(default_config(), 9000);
    assert_eq!(c.port, 9000);
    assert_eq!(c.host, "localhost");
    assert!(!c.debug);
}

#[test]
fn test_with_port_from_custom_base() {
    let base = Config { host: "example.com".to_string(), port: 80, debug: true };
    let c = with_port(base, 443);
    assert_eq!(c.port, 443);
    assert_eq!(c.host, "example.com");
    assert!(c.debug);
}
