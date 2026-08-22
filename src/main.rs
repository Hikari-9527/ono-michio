#![windows_subsystem = "windows"]
use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use softbuffer::{Context, Surface};
use soloud::{audio, AudioExt, LoadExt, Soloud};
use tiny_skia::{Color, Paint, Pixmap, PixmapPaint, Transform};
use winit::{dpi::LogicalSize, event::{Event, MouseButton, StartCause, WindowEvent}, event_loop::{ControlFlow, EventLoop}, keyboard::{Key, NamedKey}, platform::windows::WindowBuilderExtWindows, window::{WindowBuilder, WindowButtons}};

fn main() {
    let mut hovering = false;
    let event_loop = EventLoop::new().unwrap();
    let mut current_audio = 0; // 0: ono, 1: yoroshikumichi, 2: oh no
    let window = WindowBuilder::default()
        .with_inner_size(LogicalSize::new(200, 200))
        .with_title("Ono-michio by txt233")
        .with_decorations(false)
        .with_skip_taskbar(true)
        .with_resizable(false)
        .with_enabled_buttons(WindowButtons::CLOSE)
        .with_transparent(true)
        .with_visible(false)
        .with_window_level(winit::window::WindowLevel::AlwaysOnTop)
        .build(&event_loop).unwrap();

    let context = Context::new(&window).unwrap();
    let mut surface = Surface::new(&context, &window).unwrap();
    let mut surf_w: u32 = 0;
    let mut surf_h: u32 = 0;
    let mut pixmap = Pixmap::new((200 as f64 * window.scale_factor()) as u32, (200 as f64 * window.scale_factor()) as u32).unwrap();

    let pixmap_btn = Pixmap::decode_png(include_bytes!("./ono.png")).unwrap();
    let mut btn_cache: Option<Pixmap> = None;
    let mut paint = Paint::default();
    paint.anti_alias = true;

    let mut pressing = false;
    let mut press_deadline: Option<Instant> = None;

    let sl = Soloud::default().unwrap();
    let mut b1 = audio::Wav::default();
    b1.load_mem(include_bytes!("./button_01.wav")).unwrap();
    let mut b2 = audio::Wav::default();
    b2.load_mem(include_bytes!("./button_02.wav")).unwrap();
    let mut om = audio::Wav::default();
    om.load_mem(include_bytes!("./ono_michioda.wav")).unwrap();
    let mut ym = audio::Wav::default();
    ym.load_mem(include_bytes!("./yoroshikumichi.wav")).unwrap();
    let mut on = audio::Wav::default();
    on.load_mem(include_bytes!("./oh_no.wav")).unwrap();

    event_loop.run(|event, elwt| {
        match event {
            Event::NewEvents(cause) => {
                match cause {
                    StartCause::ResumeTimeReached { .. } => {
                        if pressing {
                            sl.play(&b2);
                            pressing = false;
                            press_deadline = None;
                            window.request_redraw();
                        }
                        elwt.set_control_flow(ControlFlow::Wait);
                    }
                    _ => {
                        if pressing {
                            if let Some(d) = press_deadline {
                                elwt.set_control_flow(ControlFlow::WaitUntil(d));
                            }
                        }
                    }
                }
            }
            Event::Resumed => {
                window.set_visible(true);
            },
            Event::WindowEvent {
                window_id,
                ref event
            } => {
                if window.id() == window_id {
                    match event {
                        WindowEvent::KeyboardInput {
                            device_id: _, 
                            event,
                            is_synthetic: _
                        } => {
                            if event.logical_key == Key::Named(NamedKey::Escape) {
                                elwt.exit();
                            }
                        }
                        WindowEvent::MouseInput {
                            device_id: _, 
                            state,
                            button
                        } => {
                            if state.is_pressed() {
                                if button == &MouseButton::Left {
                                    sl.stop_all();
                                    sl.play(&b1);
                                    pressing = true;
                                    let len = match current_audio {
                                        0 => om.length(),
                                        1 => ym.length(),
                                        _ => on.length(),
                                    };
                                    sl.play(match current_audio {
                                        0 => &om,
                                        1 => &ym,
                                        _ => &on,
                                    });
                                    current_audio = (current_audio + 1) % 3;
                                    press_deadline = Some(Instant::now() + Duration::from_secs_f64(len as f64));
                                    if let Some(d) = press_deadline {
                                        elwt.set_control_flow(ControlFlow::WaitUntil(d));
                                    }
                                    window.request_redraw();
                                    window.drag_window().unwrap();
                                }

                            }
                        }
                        WindowEvent::CloseRequested => {
                            elwt.exit();
                        }
                        WindowEvent::RedrawRequested => {
                            let scale_factor: f32 = window.scale_factor() as f32;
                            let w = (200.0f32 * scale_factor) as u32;
                            let h = (200.0f32 * scale_factor) as u32;
                            if pixmap.width() != w || pixmap.height() != h {
                                pixmap = Pixmap::new(w, h).unwrap();
                                btn_cache = None;
                            }
                            pixmap.fill(Color::TRANSPARENT);

                            if btn_cache.is_none() {
                                let mut bc = Pixmap::new(w, h).unwrap();
                                bc.fill(Color::TRANSPARENT);
                                let t = Transform::identity().pre_scale(scale_factor, scale_factor);
                                bc.draw_pixmap(0, 0, pixmap_btn.as_ref(), &PixmapPaint {
                                        opacity: 1.0,
                                        blend_mode: tiny_skia::BlendMode::Color,
                                        quality: tiny_skia::FilterQuality::Bicubic,
                                }, t, None);
                                btn_cache = Some(bc);
                            }

                            let transf = if pressing {
                                let x = (w as f32) * 0.05;
                                Transform::identity().pre_translate(x, x).pre_scale(0.9, 0.9)
                            } else {
                                Transform::identity()
                            };

                            pixmap.draw_pixmap(0, 0, btn_cache.as_ref().unwrap().as_ref(), &PixmapPaint {
                                    opacity: 1.0,
                                    blend_mode: tiny_skia::BlendMode::Color,
                                    quality: tiny_skia::FilterQuality::Nearest,
                            }, transf, None);

                            // 渲染
                            let iw = window.inner_size().width;
                            let ih = window.inner_size().height;
                            if iw != surf_w || ih != surf_h {
                                surface.resize(NonZeroU32::new(iw).unwrap(), NonZeroU32::new(ih).unwrap()).unwrap();
                                surf_w = iw;
                                surf_h = ih;
                            }
                            let mut buffer = surface.buffer_mut().unwrap();
                            let data = pixmap.data();
                            let (width, height) = (pixmap.width(), pixmap.height());
                            let buffer_ref = &mut buffer;

                            for i in 0..(width * height) as usize {
                                buffer_ref[i] = (data[i * 4 + 2] as u32)
                                    | (data[i * 4 + 1] as u32) << 8
                                    | (data[i * 4 + 0] as u32) << 16
                                    | (data[i * 4 + 3] as u32) << 24;
                            }

                            buffer.present().unwrap();
                        }
                        WindowEvent::CursorMoved { .. } => {
                            if !hovering {
                                hovering = true;
                                window.set_cursor_icon(winit::window::CursorIcon::Pointer);
                            }
                        }
                        WindowEvent::CursorLeft { .. } => {
                            hovering = false;
                            window.set_cursor_icon(winit::window::CursorIcon::Default);
                        }

                        _ => {
                            // window.focus_window();
                        }

                    }
                }
            }
            _ => {}
        }
    }).unwrap();
}
