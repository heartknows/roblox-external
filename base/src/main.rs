use base::{init_threads, overlay::init_ui, sdk::storage::init_storage};

fn main() {
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Debug)
        .init();

    init_storage();
    init_threads();
    init_ui();
}
