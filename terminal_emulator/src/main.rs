mod config;
mod event_handler;
mod terminal;

use event_handler::Application;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Application::new();
    app.run()
}
