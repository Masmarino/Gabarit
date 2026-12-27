// Call on the main thread, never while GPUI holds the app: AppKit tells it at once that the window moved.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{MainThreadMarker, MainThreadOnly, msg_send};
use objc2_app_kit::{
    NSBezierPath, NSColor, NSGlassEffectView, NSView, NSWindow, NSWindowOrderingMode,
};
use objc2_core_graphics::CGPath;
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CAShapeLayer, CATransaction};

pub const POINT_HEIGHT: f64 = 10.;
const HALF_FOOT: f64 = 15.;

pub struct GGlassBubble {
    view: Retained<NSView>,
    glass: Retained<NSGlassEffectView>,
    shape: Retained<CAShapeLayer>,
    rim: Retained<CAShapeLayer>,
    radius: f64,
    point: f64,
}

fn point_middle(wanted: f64, width: f64, radius: f64) -> f64 {
    let edge = radius + HALF_FOOT;
    wanted.clamp(edge, (width - edge).max(edge))
}

impl GGlassBubble {
    pub fn under_content(
        window: &NSWindow,
        radius: f64,
        point: f64,
        dark: bool,
        veil: [f64; 4],
    ) -> Option<GGlassBubble> {
        let mtm = MainThreadMarker::new()?;
        let content = window.contentView()?;
        let view = NSView::initWithFrame(NSView::alloc(mtm), content.bounds());
        view.setWantsLayer(true);
        let glass =
            NSGlassEffectView::initWithFrame(NSGlassEffectView::alloc(mtm), content.bounds());
        glass.setCornerRadius(radius);
        let [r, v, b, a] = veil;
        let ground = NSColor::colorWithSRGBRed_green_blue_alpha(r, v, b, a);
        let name = NSString::from_str(if dark {
            "NSAppearanceNameDarkAqua"
        } else {
            "NSAppearanceNameAqua"
        });
        if let Some(class) = AnyClass::get(c"NSAppearance") {
            // SAFETY: documented messages of `NSAppearance` and `NSView`, on the main thread.
            unsafe {
                let appearance: Option<Retained<AnyObject>> =
                    msg_send![class, appearanceNamed: &*name];
                let _: () = msg_send![&*view, setAppearance: appearance.as_deref()];
            }
        }
        view.addSubview(&glass);
        content.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None);
        let (shape, rim) = (CAShapeLayer::new(), CAShapeLayer::new());
        rim.setFillColor(Some(&ground.CGColor()));
        rim.setLineWidth(1.);
        rim.setStrokeColor(Some(
            &NSColor::colorWithSRGBRed_green_blue_alpha(1., 1., 1., if dark { 0.22 } else { 0.6 })
                .CGColor(),
        ));
        rim.setZPosition(1.);
        let layer = view.layer()?;
        layer.addSublayer(&rim);
        // SAFETY: the shape is the mask of this layer only, and is not one of its sublayers.
        unsafe { layer.setMask(Some(&shape)) };
        let bubble = GGlassBubble {
            view,
            glass,
            shape,
            rim,
            radius,
            point,
        };
        bubble.resize(content.bounds().size);
        Some(bubble)
    }

    pub fn resize(&self, size: NSSize) {
        let frame = NSRect::new(NSPoint::new(0., 0.), size);
        // AppKit fades any change of a layer unless told not to.
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.view.setFrame(frame);
        self.glass.setFrame(frame);
        let outline = self.outline(size);
        self.shape.setPath(Some(&outline));
        self.rim.setPath(Some(&outline));
        CATransaction::commit();
    }

    fn outline(&self, size: NSSize) -> Retained<CGPath> {
        let (l, h, r) = (size.width, size.height - POINT_HEIGHT, self.radius);
        let x = point_middle(self.point, l, r);
        let p = NSPoint::new;
        let t = NSBezierPath::bezierPath();
        t.moveToPoint(p(r, 0.));
        t.appendBezierPathWithArcFromPoint_toPoint_radius(p(l, 0.), p(l, h), r);
        t.appendBezierPathWithArcFromPoint_toPoint_radius(p(l, h), p(0., h), r);
        t.lineToPoint(p(x + HALF_FOOT, h));
        t.curveToPoint_controlPoint1_controlPoint2(
            p(x, h + POINT_HEIGHT),
            p(x + 7., h),
            p(x + 4., h + POINT_HEIGHT),
        );
        t.curveToPoint_controlPoint1_controlPoint2(
            p(x - HALF_FOOT, h),
            p(x - 4., h + POINT_HEIGHT),
            p(x - 7., h),
        );
        t.appendBezierPathWithArcFromPoint_toPoint_radius(p(0., h), p(0., 0.), r);
        t.appendBezierPathWithArcFromPoint_toPoint_radius(p(0., 0.), p(l, 0.), r);
        t.closePath();
        t.CGPath()
    }
}

pub fn show_bubble(window: &NSWindow, frame: NSRect) {
    window.setFrame_display(frame, true);
    window.setAlphaValue(1.);
    window.orderFrontRegardless();
    // macOS lets only the key window change the cursor.
    window.makeKeyWindow();
    window.invalidateShadow();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_point_shows_the_icon_without_cutting_the_corners() {
        assert_eq!(point_middle(150., 300., 18.), 150.);
        assert_eq!(point_middle(2., 300., 18.), 33.);
        assert_eq!(point_middle(299., 300., 18.), 267.);
    }
}
