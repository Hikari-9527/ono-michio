#![windows_subsystem = "windows"]
use std::num::NonZeroU32;

use softbuffer::{Context, Surface};
use soloud::{audio, AudioExt, LoadExt, Soloud};
use tiny_skia::{Color, Paint, Pixmap, PixmapPaint, Transform};
use winit::{dpi::LogicalSize, event::{Event, MouseButton, WindowEvent}, event_loop::EventLoop, keyboard::{Key, NamedKey}, platform::windows::WindowBuilderExtWindows, window::{WindowBuilder, WindowButtons}};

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
    let mut pixmap = Pixmap::new((200 as f64 * window.scale_factor()) as u32, (200 as f64 * window.scale_factor()) as u32).unwrap();

    let pixmap_btn = Pixmap::decode_png(include_bytes!("./ono.png")).unwrap();
    let mut paint = Paint::default();
    paint.anti_alias = true;

    let mut pressing = false;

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
                                    window.drag_window().unwrap();
                                }

                                if button == &MouseButton::Left {
                                    sl.stop_all();
                                    sl.play(&b1);
                                    pressing = true;
                                    {
                                    match current_audio {
                                        0 => sl.play(&om),
                                        1 => sl.play(&ym),
                                        _ => sl.play(&on),
                                    };
                                    }
                                    current_audio = (current_audio + 1) % 3;
                                    window.request_redraw();
                                }

                            } else {
                                if button == &MouseButton::Left {
                                    sl.play(&b2);
                                    pressing = false;
                                    window.request_redraw();
                                }
                                }
                        }
                        WindowEvent::CloseRequested => {
                            elwt.exit();
                        }
                        WindowEvent::RedrawRequested => {
                            pixmap.fill(Color::TRANSPARENT);
                            let scale_factor: f32 = window.scale_factor() as f32;
                            pixmap = Pixmap::new((200 as f32 * scale_factor) as u32, (200 as f32 * scale_factor) as u32).unwrap();


                            let mut transf = if pressing {
                                let x = (window.inner_size().width as f32 - window.inner_size().width as f32 * 0.9) / 2.0;
                                Transform::identity().pre_translate(x / scale_factor, x / scale_factor).pre_scale(0.9, 0.9)
                            } else {
                                Transform::identity().pre_scale(1.0, 1.0)
                            };
                            transf = transf.post_scale(scale_factor, scale_factor);

                            pixmap.draw_pixmap(0, 0, pixmap_btn.as_ref(), &PixmapPaint {
                                    opacity: 1.0,
                                    blend_mode: tiny_skia::BlendMode::Color,
                                    quality: tiny_skia::FilterQuality::Bicubic,
                            }, transf, None);

                            // 渲染
                            surface.resize(NonZeroU32::new(window.inner_size().width).unwrap(), NonZeroU32::new(window.inner_size().height).unwrap()).unwrap();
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
