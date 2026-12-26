use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use std::time::Duration;

#[no_mangle]
fn android_main(app: AndroidApp) {
    let mut sair = false;
    while !sair {
        app.poll_events(Some(Duration::from_millis(250)), |event| match event {
            PollEvent::Main(MainEvent::Destroy) => sair = true,
            PollEvent::Main(MainEvent::InputAvailable) => {
                if let Ok(mut iter) = app.input_events_iter() {
                    while iter.next(|_| InputStatus::Unhandled) {}
                }
            }
            _ => {}
        });
    }
}
