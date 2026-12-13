use laravel::config::app::App;
use laravel::config::{self, Env};

#[config::section]
fn app(env: &Env) -> App {
    App {
        name: "Movie Snob".to_owned(),
        ..App::from_env(env)
    }
}
