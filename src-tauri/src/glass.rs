use std::cell::RefCell;
use windows::{
    Foundation::{IPropertyValue, PropertyValue},
    Graphics::{
        Effects::{IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl},
        IGeometrySource2D, IGeometrySource2D_Impl,
    },
    UI::{
        Color,
        Composition::{
            CompositionBrush, CompositionEffectSourceParameter, CompositionPath,
            CompositionPathGeometry, Compositor, Desktop::DesktopWindowTarget,
        },
    },
    Win32::{
        Foundation::{E_BOUNDS, E_NOTIMPL, HWND},
        Graphics::{
            Direct2D::{
                CLSID_D2D1ColorMatrix, CLSID_D2D1GaussianBlur, Common::*, D2D1_FACTORY_TYPE_SINGLE_THREADED,
                D2D1CreateFactory, ID2D1Factory, ID2D1Geometry,
            },
            Dwm::{DWMWA_USE_HOSTBACKDROPBRUSH, DwmSetWindowAttribute},
        },
        System::WinRT::{
            Composition::ICompositorDesktopInterop, CreateDispatcherQueueController, DQTAT_COM_NONE,
            DQTYPE_THREAD_CURRENT, DispatcherQueueOptions,
            Graphics::Direct2D::{
                GRAPHICS_EFFECT_PROPERTY_MAPPING, IGeometrySource2DInterop,
                IGeometrySource2DInterop_Impl, IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl,
            },
        },
    },
    core::{BOOL, GUID, HSTRING, Interface, PCWSTR, Ref, Result, h, implement},
};
use windows_numerics::{Vector2, Vector3};

const BLUR: f32 = 30.0;
const LUMINOSITY: f32 = 0.11;
const BORDER: f32 = 2.0;
const BORDER_ALPHA: u8 = 0x20;
pub const EAR: f32 = 7.0;

#[derive(Clone, Copy)]
pub struct Shape {
    pub left: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub scale: f32,
}

struct Glass {
    outline: CompositionPathGeometry,
    factory: ID2D1Factory,
    _target: DesktopWindowTarget,
}

thread_local! {
    static GLASS: RefCell<Option<Glass>> = const { RefCell::new(None) };
}

pub fn attach(hwnd: HWND) -> Result<()> {
    unsafe {
        if let Ok(queue) = CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_NONE,
        }) {
            std::mem::forget(queue);
        }

        let enabled = BOOL(1);
        DwmSetWindowAttribute(hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, (&raw const enabled).cast(), 4)?;
    }

    let compositor = Compositor::new()?;
    let target = unsafe { compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd, false)? };
    let full = Vector2 { X: 1.0, Y: 1.0 };
    let outline = compositor.CreatePathGeometry()?;

    let root = compositor.CreateContainerVisual()?;
    root.SetRelativeSizeAdjustment(full)?;
    root.SetClip(&compositor.CreateGeometricClipWithGeometry(&outline)?)?;

    let backdrop = compositor.CreateSpriteVisual()?;
    backdrop.SetRelativeSizeAdjustment(full)?;
    let brush = glass_brush(&compositor).or_else(|e| {
        eprintln!("Sin desenfoque, uso un color liso: {e}");
        compositor.CreateColorBrushWithColor(Color { A: 255, R: 28, G: 28, B: 28 })?.cast()
    })?;
    backdrop.SetBrush(&brush)?;
    root.Children()?.InsertAtBottom(&backdrop)?;

    let border = compositor.CreateSpriteShapeWithGeometry(&outline)?;
    border.SetStrokeBrush(&compositor.CreateColorBrushWithColor(Color { A: BORDER_ALPHA, R: 255, G: 255, B: 255 })?)?;
    border.SetStrokeThickness(BORDER)?;
    let border_layer = compositor.CreateShapeVisual()?;
    border_layer.SetRelativeSizeAdjustment(full)?;
    border_layer.Shapes()?.Append(&border)?;
    root.Children()?.InsertAtTop(&border_layer)?;

    target.SetRoot(&root)?;
    root.SetOffset(Vector3 { X: 0.0, Y: 0.0, Z: 0.0 })?;

    let factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
    GLASS.set(Some(Glass { outline, factory, _target: target }));
    Ok(())
}

pub fn set_shape(shape: Shape) -> Result<()> {
    GLASS.with_borrow(|glass| {
        let Some(glass) = glass else { return Ok(()) };
        let source: IGeometrySource2D = Outline(outline(&glass.factory, shape)?).into();
        glass.outline.SetPath(&CompositionPath::Create(&source)?)
    })
}

fn glass_brush(compositor: &Compositor) -> Result<CompositionBrush> {
    let blur: IGraphicsEffect = Effect {
        id: CLSID_D2D1GaussianBlur,
        source: CompositionEffectSourceParameter::Create(h!("backdrop"))?.cast()?,
        properties: vec![
            PropertyValue::CreateSingle(BLUR)?.cast()?,
            PropertyValue::CreateUInt32(1)?.cast()?,
            PropertyValue::CreateUInt32(1)?.cast()?,
        ],
    }
    .into();

    let (r, g, b) = (0.2126, 0.7152, 0.0722);
    #[rustfmt::skip]
    let matrix = [
        1.0 - r, -r,      -r,      0.0,
        -g,      1.0 - g, -g,      0.0,
        -b,      -b,      1.0 - b, 0.0,
        0.0,     0.0,     0.0,     1.0,
        LUMINOSITY, LUMINOSITY, LUMINOSITY, 0.0,
    ];
    let luminosity: IGraphicsEffect = Effect {
        id: CLSID_D2D1ColorMatrix,
        source: blur.cast()?,
        properties: vec![
            PropertyValue::CreateSingleArray(&matrix)?.cast()?,
            PropertyValue::CreateUInt32(1)?.cast()?,
            PropertyValue::CreateBoolean(true)?.cast()?,
        ],
    }
    .into();

    let brush = compositor.CreateEffectFactory(&luminosity)?.CreateBrush()?;
    brush.SetSourceParameter(h!("backdrop"), &compositor.CreateHostBackdropBrush()?)?;
    brush.cast()
}

fn outline(factory: &ID2D1Factory, shape: Shape) -> Result<ID2D1Geometry> {
    let Shape { left, width, height, radius, scale } = shape;
    let right = left + width;
    let ear = (EAR * scale).min(height / 2.0);
    let corner = (radius * 1.3).min(height - ear).min(width / 2.0);
    let (c, e) = (corner * 0.27, ear * 0.45);
    let p = |x: f32, y: f32| Vector2 { X: x, Y: y };

    unsafe {
        let path = factory.CreatePathGeometry()?;
        let sink = path.Open()?;
        let curve = |a, b, end| sink.AddBezier(&D2D1_BEZIER_SEGMENT { point1: a, point2: b, point3: end });

        sink.BeginFigure(p(left - ear, -BORDER), D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(p(left - ear, 0.0));
        curve(p(left - e, 0.0), p(left, e), p(left, ear));
        sink.AddLine(p(left, height - corner));
        curve(p(left, height - c), p(left + c, height), p(left + corner, height));
        sink.AddLine(p(right - corner, height));
        curve(p(right - c, height), p(right, height - c), p(right, height - corner));
        sink.AddLine(p(right, ear));
        curve(p(right, e), p(right + e, 0.0), p(right + ear, 0.0));
        sink.AddLine(p(right + ear, -BORDER));
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close()?;
        path.cast()
    }
}

#[implement(IGeometrySource2D, IGeometrySource2DInterop)]
struct Outline(ID2D1Geometry);

impl IGeometrySource2D_Impl for Outline_Impl {}
impl IGeometrySource2DInterop_Impl for Outline_Impl {
    fn GetGeometry(&self) -> Result<ID2D1Geometry> {
        Ok(self.0.clone())
    }
    fn TryGetGeometryUsingFactory(&self, _: Ref<ID2D1Factory>) -> Result<ID2D1Geometry> {
        Err(E_NOTIMPL.into())
    }
}

#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct Effect {
    id: GUID,
    source: IGraphicsEffectSource,
    properties: Vec<IPropertyValue>,
}

impl IGraphicsEffectSource_Impl for Effect_Impl {}
impl IGraphicsEffect_Impl for Effect_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(HSTRING::new())
    }
    fn SetName(&self, _: &HSTRING) -> Result<()> {
        Ok(())
    }
}
impl IGraphicsEffectD2D1Interop_Impl for Effect_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(self.id)
    }
    fn GetNamedPropertyMapping(&self, _: &PCWSTR, _: *mut u32, _: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING) -> Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(self.properties.len() as u32)
    }
    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        self.properties.get(index as usize).cloned().ok_or(E_BOUNDS.into())
    }
    fn GetSource(&self, _: u32) -> Result<IGraphicsEffectSource> {
        Ok(self.source.clone())
    }
    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}
