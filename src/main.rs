use glfw::Context;

use crate::utils::process_events;

mod utils;

const SCR_WIDTH: u32 = 800;
const SCR_HEIGHT: u32 = 600;

fn main() {
    // Configurar
    let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();

    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(
        glfw::OpenGlProfileHint::Core,
    ));

    let (mut window, events) = glfw.with_primary_monitor(|f, m| {
        f.create_window(
            SCR_WIDTH,
            SCR_HEIGHT,
            "BlackHole Simulator",
            m.map_or(glfw::WindowMode::Windowed, |monitor| {
                glfw::WindowMode::FullScreen(monitor)
            }),
        )
        .expect("Error al crear ventana")
    });

    window.make_current();
    window.set_key_polling(true);
    window.set_framebuffer_size_polling(true);

    // Cargar punteros de OpenGL????
    gl::load_with(|symbol| {
        window
            .get_proc_address(symbol) // -> Option<unsafe fn()>
            // Esto se hace porque devuelve un Option<unsafe fn()> y con el .map_or
            // podemos poner (si es nulo, deja un nulo, si tiene valor regresa un _ con el valor)
            .map_or(std::ptr::null(), |f| f as *const _)
    });

    // loop
    while !window.should_close() {
        // Eventos
        process_events(&mut window, &events);

        // glfw
        window.swap_buffers();
        glfw.poll_events();
    }
}
