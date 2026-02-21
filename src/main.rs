use wayland_client::protocol::wl_registry;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_pointer;
use wayland_client::Connection;
use wayland_client::QueueHandle;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1;

struct AppData {
    axis: wl_pointer::Axis,
    distance: f64,
    done: bool,
}

fn scroll (pointer: &ZwlrVirtualPointerV1, axis: wl_pointer::Axis, distance: f64) {
    let time = std::time::UNIX_EPOCH.elapsed().unwrap().as_millis() as u32;
    pointer.axis(time, axis, distance);
    pointer.axis_source(wl_pointer::AxisSource::Wheel);
    pointer.frame();
}

impl wayland_client::Dispatch<WlRegistry, ()> for AppData { fn event(
    state: &mut AppData,
    registry: &WlRegistry,
    event: wl_registry::Event,
    _: &(),
    _: &Connection,
    qh: &QueueHandle<AppData>,
) {
    if let wl_registry::Event::Global { name, interface, version } = event {
        if interface == "zwlr_virtual_pointer_manager_v1" {
            let manager = registry.bind::<ZwlrVirtualPointerManagerV1, _, _>(name, version, qh, ());
            let pointer = manager.create_virtual_pointer(None, &qh, ());
            scroll(&pointer, state.axis, state.distance);
            state.done = true;
        }
    }
}}

fn usage(arg0: &str) -> ! {
    eprintln!("Usage: {} up|down|left|right", arg0);
    eprintln!("  Send a mouse scroll-wheel event to the Wayland compositor");
    std::process::exit(1);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args();
    let arg0 = args.next().unwrap();
    if args.len() != 1 {
        usage(&arg0);
    }
    let (axis, distance): (wl_pointer::Axis, f64) = match args.next() {
        Some(arg) if arg == "up" =>    (wl_pointer::Axis::VerticalScroll,   -15.0),
        Some(arg) if arg == "down" =>  (wl_pointer::Axis::VerticalScroll,    15.0),
        Some(arg) if arg == "left" =>  (wl_pointer::Axis::HorizontalScroll, -15.0),
        Some(arg) if arg == "right" => (wl_pointer::Axis::HorizontalScroll,  15.0),
        _ => usage(&arg0)
    };

    let mut app_data = AppData {
        axis,
        distance,
        done: false,
    };

    let conn = wayland_client::Connection::connect_to_env()?;
    let mut event_queue = conn.new_event_queue::<AppData>();
    let qh = event_queue.handle();
    let display = conn.display();
    display.get_registry(&qh, ());
    loop {
        event_queue.blocking_dispatch(&mut app_data)?;
        if app_data.done == true {
            conn.flush()?;
            event_queue.roundtrip(&mut app_data)?;
            return Ok(());
        }
    }
}

impl wayland_client::Dispatch<ZwlrVirtualPointerManagerV1, ()> for AppData { fn event(
        _: &mut AppData,
        _: &ZwlrVirtualPointerManagerV1,
        _: zwlr_virtual_pointer_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl wayland_client::Dispatch<ZwlrVirtualPointerV1, ()> for AppData { fn event(
        _: &mut AppData,
        _: &ZwlrVirtualPointerV1,
        _: zwlr_virtual_pointer_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
