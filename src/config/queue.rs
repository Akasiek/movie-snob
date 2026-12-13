use laravel::config::queue::Queue;
use laravel::config::{self, Env};

// No queue worker runs, so anything queued (e.g. mail) runs inline.
#[config::section]
fn queue(env: &Env) -> Queue {
    Queue {
        default: "sync".to_owned(),
        ..Queue::from_env(env)
    }
}
