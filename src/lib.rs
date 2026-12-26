use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use std::time::Duration;

#[no_mangle]
fn android_main(app: AndroidApp) {
    loop {
        app.poll_events(Some(Duration::from_millis(250)), |event| match event {
            PollEvent::Main(MainEvent::Destroy) => return,
            _ => {
                app.input_events(|_| InputStatus::Unhandled);
            }
        });
    }
}
