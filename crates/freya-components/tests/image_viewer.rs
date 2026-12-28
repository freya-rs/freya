use std::{
    rc::Rc,
    time::Duration,
};

use freya::prelude::*;
use freya_components::cache::{
    Asset,
    AssetAge,
    AssetCacher,
    AssetConfiguration,
    use_asset,
};
use freya_core::elements::{
    image::ImageElement,
    label::LabelElement,
};
use freya_engine::prelude::SkImage;
use freya_testing::prelude::*;

#[test]
pub fn image_viewer_source_change() {
    fn image_viewer_app() -> impl IntoElement {
        let mut index = use_state(|| 0);

        let sources: [ImageSource; 2] = [
            ("logo-a", include_bytes!("../../../examples/rust_logo.png")).into(),
            ("logo-b", include_bytes!("../../../examples/rust_logo.png")).into(),
        ];

        rect()
            .child(
                ImageViewer::new(sources[index()].clone())
                    .width(Size::px(300.))
                    .height(Size::px(300.)),
            )
            .child(
                Button::new()
                    .on_press(move |_| *index.write() = (index() + 1) % sources.len())
                    .child("Switch"),
            )
    }

    let mut test = launch_test(image_viewer_app);
    test.sync_and_update();

    let image = find::element_type::<ImageElement>();
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&image).find().is_some()
    });
    let initial_image = test.query(&image).get().downcast::<ImageElement>().unwrap();

    test.click(&find::text("Switch"));
    test.sync_and_update();

    // The new source should be loading, showing the loader again
    let loader_rect = test
        .query(&find::predicate("centered rectangle", |_, element| {
            Rect::try_downcast(element)
                .is_some_and(|rect| rect.layout.main_alignment == Alignment::Center)
        }))
        .first();
    assert!(
        loader_rect.is_some(),
        "Should show loading indicator after source change"
    );

    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&image)
            .find()
            .and_then(|node| node.downcast::<ImageElement>())
            .is_some_and(|element| element.image_handle != initial_image.image_handle)
    });
}

#[test]
pub fn image_viewer_asset_age_zero_clears_cache_on_unmount() {
    fn app() -> impl IntoElement {
        let mut show = use_state(|| true);
        let cacher = use_hook(AssetCacher::get);

        rect()
            .child(format!("size:{}", cacher.size()))
            .child(
                Button::new()
                    .on_press(move |_| *show.write() = false)
                    .child("hide"),
            )
            .maybe(show(), |r| {
                r.child(
                    ImageViewer::new((
                        "rust-logo-zero-age",
                        include_bytes!("../../../examples/rust_logo.png"),
                    ))
                    .asset_age(AssetAge::zero())
                    .width(Size::px(300.))
                    .height(Size::px(300.)),
                )
            })
    }

    let mut test = launch_test(app);
    test.sync_and_update();

    test.poll(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(200),
    );
    test.sync_and_update();

    let read_size = |test: &mut TestingRunner| {
        test.poll(
            std::time::Duration::from_millis(1),
            std::time::Duration::from_millis(50),
        );
        test.sync_and_update();
        test.query(&find::element_type::<LabelElement>())
            .all()
            .into_iter()
            .find_map(|l| {
                Label::try_downcast(&*l.element())
                    .unwrap()
                    .text
                    .strip_prefix("size:")
                    .map(|s| s.to_string())
            })
            .unwrap()
    };

    assert_eq!(read_size(&mut test), "1");

    test.click_at((20.0, 30.0));
    test.sync_and_update();

    test.poll(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(200),
    );
    test.sync_and_update();

    assert_eq!(read_size(&mut test), "0");
}

#[test]
pub fn image_viewer_load_and_render() {
    fn image_viewer_app() -> impl IntoElement {
        let source: ImageSource = (
            "rust-logo",
            include_bytes!("../../../examples/rust_logo.png"),
        )
            .into();

        ImageViewer::new(source)
            .width(Size::px(300.))
            .height(Size::px(300.))
    }

    let mut test = launch_test(image_viewer_app);
    test.sync_and_update();

    // Initially should show a loading indicator (CircularLoader)
    let loader_rect = test
        .query(&find::predicate("centered rectangle", |_, element| {
            Rect::try_downcast(element)
                .is_some_and(|rect| rect.layout.main_alignment == Alignment::Center)
        }))
        .first();

    assert!(
        loader_rect.is_some(),
        "Should show loading indicator initially"
    );

    let image = find::element_type::<ImageElement>();
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&image).find().is_some()
    });
}

#[test]
pub fn image_viewer_custom_error_renderer() {
    fn image_viewer_app() -> impl IntoElement {
        let source: ImageSource = std::path::PathBuf::from("/non/existent/image.png").into();

        ImageViewer::new(source)
            .width(Size::px(300.))
            .height(Size::px(300.))
            .error_renderer(|err: String| label().text(format!("custom-error: {err}")))
    }

    let mut test = launch_test(image_viewer_app);
    test.sync_and_update();

    let custom_error = find::text_matching(|text| text.starts_with("custom-error:"));
    test.wait_until(Duration::from_secs(1), |test| {
        test.query(&custom_error).find().is_some()
    });
}

#[test]
pub fn asset_load_completing_after_unmount_does_not_leak() {
    #[derive(PartialEq)]
    struct Tile {
        config: AssetConfiguration,
    }

    impl Component for Tile {
        fn render(&self) -> impl IntoElement {
            let _asset = use_asset(&self.config);
            rect()
        }
    }

    fn app() -> impl IntoElement {
        let mut show = use_state(|| true);
        let cacher = use_hook(AssetCacher::get);
        let config = AssetConfiguration::new("wallpaper-tile", AssetAge::zero());
        let load_config = config.clone();

        rect()
            .child(format!("size:{}", cacher.size()))
            .child(
                Button::new()
                    .on_press(move |_| *show.write() = false)
                    .child("leave"),
            )
            .child(
                Button::new()
                    .on_press(move |_| {
                        let mut cacher = cacher;
                        cacher.update_asset(load_config.clone(), Asset::Cached(Rc::new(())));
                    })
                    .child("late-load"),
            )
            .maybe(show(), move |r| r.child(Tile { config }))
    }

    let read_size = |test: &mut TestingRunner| {
        test.poll(
            std::time::Duration::from_millis(1),
            std::time::Duration::from_millis(50),
        );
        test.sync_and_update();
        test.query(&find::element_type::<LabelElement>())
            .all()
            .into_iter()
            .find_map(|l| {
                Label::try_downcast(&*l.element())
                    .unwrap()
                    .text
                    .strip_prefix("size:")
                    .map(|s| s.to_string())
            })
            .unwrap()
    };

    let click_label = |test: &mut TestingRunner, text: &str| {
        let button = test.query(&find::text(text)).get();
        let area = button.layout().area;
        test.click_at(area.center().to_f64());
    };

    let mut test = launch_test(app);
    test.sync_and_update();
    test.poll(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(200),
    );
    test.sync_and_update();

    assert_eq!(
        read_size(&mut test),
        "1",
        "the tile's asset should be cached while it is mounted"
    );

    click_label(&mut test, "leave");
    test.sync_and_update();
    test.poll(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(200),
    );
    test.sync_and_update();

    assert_eq!(
        read_size(&mut test),
        "0",
        "the asset should be evicted once the tile is gone"
    );

    click_label(&mut test, "late-load");
    test.sync_and_update();
    test.poll(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(200),
    );
    test.sync_and_update();

    assert_eq!(
        read_size(&mut test),
        "0",
        "a load that completes after eviction must not resurrect the cache entry"
    );
}

#[test]
pub fn image_viewer_source_change_clears_previous_asset() {
    fn app() -> impl IntoElement {
        let mut index = use_state(|| 0usize);
        let cacher = use_hook(AssetCacher::get);

        let sources: [ImageSource; 2] = [
            ("logo-a", include_bytes!("../../../examples/rust_logo.png")).into(),
            ("logo-b", include_bytes!("../../../examples/rust_logo.png")).into(),
        ];

        rect()
            .child(format!("size:{}", cacher.size()))
            .child(
                ImageViewer::new(sources[index()].clone())
                    .asset_age(AssetAge::zero())
                    .width(Size::px(300.))
                    .height(Size::px(300.)),
            )
            .child(
                Button::new()
                    .on_press(move |_| *index.write() = (index() + 1) % 2)
                    .child("switch"),
            )
    }

    let read_size = |test: &mut TestingRunner| {
        test.poll(
            std::time::Duration::from_millis(1),
            std::time::Duration::from_millis(50),
        );
        test.sync_and_update();
        test.query(&find::element_type::<LabelElement>())
            .all()
            .into_iter()
            .find_map(|l| {
                Label::try_downcast(&*l.element())
                    .unwrap()
                    .text
                    .strip_prefix("size:")
                    .map(|s| s.to_string())
            })
            .unwrap()
    };

    let mut test = launch_test(app);
    test.sync_and_update();
    test.poll(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(200),
    );
    test.sync_and_update();

    assert_eq!(
        read_size(&mut test),
        "1",
        "only the first source should be cached"
    );

    let button = test.query(&find::text("switch")).get();
    let button_area = button.layout().area;
    test.click_at(button_area.center().to_f64());
    test.sync_and_update();
    test.poll(
        std::time::Duration::from_millis(1),
        std::time::Duration::from_millis(200),
    );
    test.sync_and_update();

    assert_eq!(
        read_size(&mut test),
        "1",
        "the previous source should be evicted after switching, leaving only the new one"
    );
}

/// Mount an [`ImageViewer`] over a black background and wait until its image is rendered.
fn launch_loaded_image(source: ImageSource, width: f32, height: f32) -> TestingRunner {
    let mut test = launch_test(move || {
        rect().background(Color::BLACK).child(
            ImageViewer::new(source.clone())
                .a11y_alt("AVIF")
                .width(Size::px(width))
                .height(Size::px(height)),
        )
    });
    test.wait_until(Duration::from_secs(6), |test| {
        test.query(&find::role_and_name(AccessibilityRole::Image, "AVIF"))
            .find()
            .is_some()
    });
    test
}

fn snapshot(test: &mut TestingRunner) -> SkImage {
    SkImage::from_encoded(test.render())
        .and_then(|image| image.make_raster_image(None, None))
        .unwrap()
}

/// Assert a rendered color with some tolerance for rounding.
fn assert_color(snapshot: &SkImage, position: (i32, i32), expected: (u8, u8, u8)) {
    let color = snapshot.peek_pixels().unwrap().get_color(position);
    let difference = color
        .r()
        .abs_diff(expected.0)
        .max(color.g().abs_diff(expected.1))
        .max(color.b().abs_diff(expected.2));
    assert!(
        difference <= 2,
        "expected {expected:?} at {position:?} but got {color:?}"
    );
}

#[test]
pub fn image_viewer_renders_translucent_avif() {
    // Blocks of 16 pixels in transparent red, opaque green and half transparent blue.
    let avif = include_bytes!("./fixtures/translucent.avif");
    // Some encoders write the generic HEIF brand first.
    let mut generic_brand = avif.to_vec();
    generic_brand[8..12].copy_from_slice(b"mif1");

    for bytes in [avif.to_vec(), generic_brand] {
        let source = ImageSource::from(bytes::Bytes::from(bytes));
        let mut test = launch_loaded_image(source, 96., 32.);

        let snapshot = snapshot(&mut test);
        assert_color(&snapshot, (8, 16), (0, 0, 0));
        assert_color(&snapshot, (48, 16), (0, 255, 0));
        assert_color(&snapshot, (88, 16), (0, 0, 128));

        // The hidden red must not bleed into the edge of the green block.
        let pixels = snapshot.peek_pixels().unwrap();
        assert!((24..40).all(|x| pixels.get_color((x, 16)).r() == 0));
    }
}

#[test]
pub fn image_viewer_downsamples_rotated_10_bit_avif() {
    // Stored as 32x16 with orange on the left and blue on the right.
    let source = ImageSource::from(include_bytes!("./fixtures/rotated_10_bit.avif"));
    let mut test = launch_loaded_image(source, 8., 16.);

    let image = test
        .query(&find::role_and_name(AccessibilityRole::Image, "AVIF"))
        .get()
        .downcast::<ImageElement>()
        .unwrap()
        .image_handle
        .image
        .clone();
    assert_eq!((image.width(), image.height()), (8, 16));

    let snapshot = snapshot(&mut test);
    assert_color(&snapshot, (4, 4), (20, 60, 200));
    assert_color(&snapshot, (4, 12), (200, 60, 20));
}

#[test]
pub fn image_viewer_reports_truncated_avif() {
    let avif: &[u8] = include_bytes!("./fixtures/translucent.avif");
    let source = ImageSource::from(&avif[..avif.len() - 40]);
    let mut test = launch_test(move || ImageViewer::new(source.clone()));

    let error = find::text("Failed to decode Image.");
    test.wait_until(Duration::from_secs(6), |test| {
        test.query(&error).find().is_some()
    });
}
