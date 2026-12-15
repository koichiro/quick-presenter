use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Image, LogicalSize, Rgb8Pixel, SharedPixelBuffer, VecModel};

slint::include_modules!();

struct MeasurementPlatform;

impl Platform for MeasurementPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer))
    }
}

#[test]
fn persistent_presenter_measures_new_comments_after_audience_hide_and_show() {
    slint::platform::set_platform(Box::new(MeasurementPlatform)).unwrap();
    let presenter = PresenterWindow::new().unwrap();
    let audience = AudienceWindow::new().unwrap();
    presenter.show().unwrap();
    audience.show().unwrap();

    presenter.set_comment_measure_text("Hello 世界".into());
    let short_width = presenter.get_comment_measure_width();
    assert!(short_width > 100.0, "32px comment width: {short_width}");
    presenter.set_comment_measure_text("Hello 世界 Hello 世界".into());
    let long_width = presenter.get_comment_measure_width();
    assert!(long_width > short_width * 1.8);

    for _ in 0..3 {
        audience.hide().unwrap();
        audience.show().unwrap();
        presenter.set_comment_measure_text("Hello 世界".into());
        assert_eq!(presenter.get_comment_measure_width(), short_width);
        presenter.set_comment_measure_text("Hello 世界 Hello 世界".into());
        assert_eq!(presenter.get_comment_measure_width(), long_width);
    }
}

#[test]
fn scrolling_comment_is_legible_on_light_and_dark_slides_in_a_small_window() {
    slint::platform::set_platform(Box::new(MeasurementPlatform)).unwrap();
    let presenter = PresenterWindow::new().unwrap();
    let audience = AudienceWindow::new().unwrap();
    presenter.show().unwrap();
    audience.show().unwrap();
    audience.window().set_size(LogicalSize::new(800.0, 450.0));

    // Use basic Latin so the renderer has glyphs even without CJK fonts in CI.
    let text = "Hello";
    presenter.set_comment_measure_text(text.into());
    audience.set_audience_comments(
        Rc::new(VecModel::from(vec![CommentOverlayItem {
            text: text.into(),
            x: 256.0,
            y: 48.0,
            width: presenter.get_comment_measure_width(),
        }]))
        .into(),
    );

    for shade in [255, 0] {
        let mut slide = SharedPixelBuffer::<Rgb8Pixel>::new(16, 9);
        slide.make_mut_slice().fill(Rgb8Pixel {
            r: shade,
            g: shade,
            b: shade,
        });
        audience.set_page_image(Image::from_rgb8(slide));
        let snapshot = audience.window().take_snapshot().unwrap();
        assert_eq!((snapshot.width(), snapshot.height()), (800, 450));
        let pixel = |x: usize, y: usize| snapshot.as_slice()[y * 800 + x];

        // The glyphs start near x=160. The nearby slide should stay visible.
        assert_eq!(pixel(157, 32).r, shade, "slide next to the comment");
        assert_eq!(pixel(170, 58).r, shade, "slide beneath the glyphs");
        let contrasting_pixels = (32..58)
            .flat_map(|y| (158..240).map(move |x| pixel(x, y).r))
            .filter(|&red| if shade == 255 { red < 128 } else { red > 240 })
            .count();
        assert!(
            contrasting_pixels > 20,
            "comment should contrast against slide shade {shade}"
        );
    }
}
