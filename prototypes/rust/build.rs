fn main() {
    let mut config = prost_build::Config::new();
    config.compile_protos(&["../../schemas/context_sync.proto"], &["../../schemas/"]).unwrap();
}
