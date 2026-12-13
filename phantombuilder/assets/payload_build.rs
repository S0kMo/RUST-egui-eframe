fn main() {
    #[cfg(windows)]
    {
        if std::path::Path::new("app.rc").exists() {
            embed_resource::compile("app.rc", embed_resource::NONE);
        }
    }
}