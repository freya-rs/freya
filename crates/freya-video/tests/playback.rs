use std::{
    fs,
    io,
    path::{
        Path,
        PathBuf,
    },
    time::Duration,
};

use freya_components::button::Button;
use freya_core::elements::image::{
    ImageElement,
    ImageHandle,
    image,
};
use freya_testing::prelude::*;
use freya_video::{
    ensure_ffmpeg,
    use_video,
};
use torin::prelude::Size;

const SAMPLE_URL: &str = "https://media.w3.org/2010/05/sintel/trailer.mp4";

fn sample_video_path() -> PathBuf {
    std::env::temp_dir().join("freya-video-test-sintel-trailer.mp4")
}

fn download_sample(path: &Path) {
    if fs::metadata(path).is_ok_and(|meta| meta.len() > 0) {
        return;
    }
    let mut response = ureq::get(SAMPLE_URL)
        .call()
        .expect("failed to download the sample video");
    let mut file = fs::File::create(path).expect("failed to create the temp video file");
    io::copy(&mut response.body_mut().as_reader(), &mut file)
        .expect("failed to write the temp video file");
}

fn app() -> impl IntoElement {
    let mut player = use_video(sample_video_path);
    rect()
        .child(
            rect()
                .width(Size::fill())
                .height(Size::px(200.))
                .maybe_child(player.frame().map(image)),
        )
        .child(
            Button::new()
                .on_press(move |_| player.pause())
                .child("pause"),
        )
        .child(Button::new().on_press(move |_| player.play()).child("play"))
        .child(
            Button::new()
                .on_press(move |_| player.seek(Duration::from_secs(2), Duration::ZERO))
                .child("seek"),
        )
        .child(Button::new().on_press(move |_| player.stop()).child("stop"))
}

fn current_frame(test: &TestingRunner) -> Option<ImageHandle> {
    test.query(&find::element_type::<ImageElement>())
        .first()
        .and_then(|node| node.downcast::<ImageElement>())
        .map(|element| element.image_handle.clone())
}

#[test]
fn playback_controls() {
    ensure_ffmpeg().expect("failed to prepare ffmpeg");
    download_sample(&sample_video_path());

    let mut test = launch_test(app);

    test.wait_until(Duration::from_secs(25), |test| {
        current_frame(test).is_some()
    });
    let first = current_frame(&test).expect("the first frame should decode and render");
    test.wait_until(Duration::from_secs(25), |test| {
        current_frame(test).is_some_and(|frame| frame != first)
    });

    test.click(&find::text("pause"));
    test.poll(Duration::from_millis(16), Duration::from_secs(1));
    test.sync_and_update();
    let paused = current_frame(&test).expect("a frame should stay visible while paused");
    for _ in 0..6 {
        test.poll(Duration::from_millis(16), Duration::from_millis(250));
        test.sync_and_update();
        assert!(
            current_frame(&test).as_ref() == Some(&paused),
            "the frame should not advance while paused"
        );
    }

    test.click(&find::text("play"));
    test.wait_until(Duration::from_secs(25), |test| {
        current_frame(test).is_some_and(|frame| frame != paused)
    });

    let before_seek = current_frame(&test).expect("a frame before seeking");
    test.click(&find::text("seek"));
    test.wait_until(Duration::from_secs(25), |test| {
        current_frame(test).is_some_and(|frame| frame != before_seek)
    });

    test.click(&find::text("stop"));
    test.wait_until(Duration::from_secs(10), |test| {
        current_frame(test).is_none()
    });
}
