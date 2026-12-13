use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Tmdb {
    /// TMDB v4 API Read Access Token.
    #[env("TMDB_TOKEN", required)]
    pub token: String,
}
