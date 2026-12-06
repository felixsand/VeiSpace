uniffi::setup_scaffolding!();

#[uniffi::export]
pub fn engine_version() -> String {
    veispace::VERSION.to_owned()
}
