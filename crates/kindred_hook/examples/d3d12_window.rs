#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "a Win32 and D3D12 test window drives raw COM and loader calls"
)]
mod window {
    use std::time::{Duration, Instant};

    use hudhook::windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
    use hudhook::windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
    use hudhook::windows::Win32::Graphics::Direct3D12::*;
    use hudhook::windows::Win32::Graphics::Dxgi::Common::*;
    use hudhook::windows::Win32::Graphics::Dxgi::*;
    use hudhook::windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use hudhook::windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
    use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::VK_F4;
    use hudhook::windows::Win32::UI::WindowsAndMessaging::*;
    use hudhook::windows::core::{Interface, PCWSTR, w};
    use kindred_overlay_client::{Hotkey, Overlay, OverlayConfig, Panel, Renderer, start};
    use kindred_panel_wire::{Item, ItemKind, Page, Schema, ToOverlay};

    const WINDOW_WIDTH: i32 = 640;
    const WINDOW_HEIGHT: i32 = 480;
    const BUFFER_COUNT: u32 = 2;
    const FRAMES_PER_REPORT: u64 = 60;
    const HOTKEY_AFTER: Duration = Duration::from_secs(8);
    const SECOND_HOTKEY_AFTER: Duration = Duration::from_secs(14);
    const PLAIN_RUN_TIME: Duration = Duration::from_secs(10);
    const HOOKED_RUN_TIME: Duration = Duration::from_secs(25);
    const SCHEMA_AFTER: Duration = Duration::from_secs(5);
    const CLIENT_PAGE_TITLE: &str = "Client panel";
    const CLIENT_SCHEMA_REVISION: u32 = 1;

    const REPORT_LOG_PATH: &str = "d3d12_window.log";

    fn report(line: &str) {
        println!("{line}");
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(REPORT_LOG_PATH)
        {
            let _ = std::io::Write::write_all(&mut file, format!("{line}\n").as_bytes());
        }
    }

    struct Frame {
        queue: ID3D12CommandQueue,
        swap_chain: IDXGISwapChain3,
        rtv_heap: ID3D12DescriptorHeap,
        rtv_size: usize,
        targets: Vec<ID3D12Resource>,
        allocator: ID3D12CommandAllocator,
        list: ID3D12GraphicsCommandList,
        fence: ID3D12Fence,
        fence_value: u64,
        event: HANDLE,
    }

    extern "system" fn window_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_DESTROY {
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    fn create_window() -> HWND {
        unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_proc),
                hInstance: instance.into(),
                lpszClassName: w!("KindredD3D12Window"),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap(),
                ..Default::default()
            };
            RegisterClassW(&class);
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("KindredD3D12Window"),
                w!("kindred d3d12 test window"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                100,
                100,
                WINDOW_WIDTH,
                WINDOW_HEIGHT,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .unwrap()
        }
    }

    fn create_frame(hwnd: HWND) -> Frame {
        unsafe {
            let factory: IDXGIFactory4 = CreateDXGIFactory1().unwrap();
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(None, D3D_FEATURE_LEVEL_11_0, &mut device).unwrap();
            let device = device.unwrap();
            let queue: ID3D12CommandQueue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                    Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                    ..Default::default()
                })
                .unwrap();
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: WINDOW_WIDTH as u32,
                Height: WINDOW_HEIGHT as u32,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: BUFFER_COUNT,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                ..Default::default()
            };
            let swap_chain: IDXGISwapChain3 = factory
                .CreateSwapChainForHwnd(&queue, hwnd, &desc, None, None)
                .unwrap()
                .cast()
                .unwrap();
            let rtv_heap: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                    NumDescriptors: BUFFER_COUNT,
                    ..Default::default()
                })
                .unwrap();
            let rtv_size =
                device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) as usize;
            let start = rtv_heap.GetCPUDescriptorHandleForHeapStart();
            let mut targets = Vec::new();
            for index in 0..BUFFER_COUNT {
                let target: ID3D12Resource = swap_chain.GetBuffer(index).unwrap();
                let handle = D3D12_CPU_DESCRIPTOR_HANDLE {
                    ptr: start.ptr + index as usize * rtv_size,
                };
                device.CreateRenderTargetView(&target, None, handle);
                targets.push(target);
            }
            let allocator: ID3D12CommandAllocator = device
                .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)
                .unwrap();
            let list: ID3D12GraphicsCommandList = device
                .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
                .unwrap();
            list.Close().unwrap();
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            let event = CreateEventW(None, false, false, PCWSTR::null()).unwrap();
            Frame {
                queue,
                swap_chain,
                rtv_heap,
                rtv_size,
                targets,
                allocator,
                list,
                fence,
                fence_value: 0,
                event,
            }
        }
    }

    fn transition(
        target: &ID3D12Resource,
        before: D3D12_RESOURCE_STATES,
        after: D3D12_RESOURCE_STATES,
    ) -> D3D12_RESOURCE_BARRIER {
        D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: unsafe { std::mem::transmute_copy(target) },
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                    StateBefore: before,
                    StateAfter: after,
                }),
            },
        }
    }

    fn draw_frame(frame: &mut Frame, frame_number: u64) {
        unsafe {
            let index = frame.swap_chain.GetCurrentBackBufferIndex();
            let target = &frame.targets[index as usize];
            frame.allocator.Reset().unwrap();
            frame.list.Reset(&frame.allocator, None).unwrap();
            frame.list.ResourceBarrier(&[transition(
                target,
                D3D12_RESOURCE_STATE_PRESENT,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
            )]);
            let handle = D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: frame.rtv_heap.GetCPUDescriptorHandleForHeapStart().ptr
                    + index as usize * frame.rtv_size,
            };
            let phase = (frame_number % 240) as f32 / 240.0;
            frame
                .list
                .ClearRenderTargetView(handle, &[0.1, 0.1 + 0.3 * phase, 0.4, 1.0], None);
            frame.list.ResourceBarrier(&[transition(
                target,
                D3D12_RESOURCE_STATE_RENDER_TARGET,
                D3D12_RESOURCE_STATE_PRESENT,
            )]);
            frame.list.Close().unwrap();
            let lists = [Some(frame.list.cast::<ID3D12CommandList>().unwrap())];
            frame.queue.ExecuteCommandLists(&lists);
            frame.swap_chain.Present(1, DXGI_PRESENT(0)).ok().unwrap();
            frame.fence_value += 1;
            frame.queue.Signal(&frame.fence, frame.fence_value).unwrap();
            if frame.fence.GetCompletedValue() < frame.fence_value {
                frame
                    .fence
                    .SetEventOnCompletion(frame.fence_value, frame.event)
                    .unwrap();
                WaitForSingleObject(frame.event, 2000);
            }
        }
    }

    fn start_hook(dll_path: &str) -> Option<Overlay> {
        let config = OverlayConfig::new()
            .renderer(Renderer::Dx12)
            .log("kindred_hosted.log")
            .hotkey(Hotkey::F4)
            .mute_xinput(true);
        match start(std::path::Path::new(dll_path), &config) {
            Ok(overlay) => {
                report("overlay client started");
                Some(overlay)
            }
            Err(error) => {
                report(&format!("overlay client failed: {error}"));
                None
            }
        }
    }

    fn send_client_schema(panel: &Panel) {
        let schema = Schema {
            protocol: kindred_panel_wire::PROTOCOL_VERSION,
            revision: CLIENT_SCHEMA_REVISION,
            pages: vec![Page {
                id: 1,
                title: CLIENT_PAGE_TITLE,
                items: vec![
                    Item {
                        id: 1,
                        label: "Sent through Panel::send",
                        kind: ItemKind::Heading,
                    },
                    Item {
                        id: 2,
                        label: "Client toggle",
                        kind: ItemKind::Toggle(false),
                    },
                ],
            }],
        };
        let result = panel.send(&ToOverlay::Schema(schema));
        report(&format!("Panel::send(Schema) returned {result:?}"));
    }

    fn drain_game_messages(panel: &mut Panel) {
        while let Some(message) = panel.recv() {
            report(&format!("Panel::recv got {message:?}"));
        }
    }

    fn send_hotkey(hwnd: HWND) {
        unsafe {
            let key = WPARAM(VK_F4.0 as usize);
            let _ = PostMessageW(Some(hwnd), WM_KEYDOWN, key, LPARAM(0x0152_0001));
            let _ = PostMessageW(Some(hwnd), WM_KEYUP, key, LPARAM(0xC152_0001u32 as isize));
        }
        report("posted F4 to the window");
    }

    pub fn run() {
        let hook_dll = std::env::args().nth(1);
        let hwnd = create_window();
        let mut frame = create_frame(hwnd);
        let overlay = hook_dll.as_deref().and_then(start_hook);
        let mut panel = overlay.as_ref().map(Overlay::panel);
        let mut schema_sent = false;
        let started = Instant::now();
        let mut frame_number = 0_u64;
        let mut hotkey_sent = false;
        let mut second_hotkey_sent = false;
        let mut message = MSG::default();
        'frames: loop {
            unsafe {
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    if message.message == WM_QUIT {
                        break 'frames;
                    }
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            draw_frame(&mut frame, frame_number);
            frame_number += 1;
            if frame_number.is_multiple_of(FRAMES_PER_REPORT) {
                report(&format!("presented {frame_number} frames"));
            }
            if let Some(panel) = panel.as_mut() {
                drain_game_messages(panel);
                if !schema_sent && started.elapsed() > SCHEMA_AFTER {
                    send_client_schema(panel);
                    schema_sent = true;
                }
            }
            if hook_dll.is_some() && !hotkey_sent && started.elapsed() > HOTKEY_AFTER {
                send_hotkey(hwnd);
                hotkey_sent = true;
            }
            if hook_dll.is_some() && !second_hotkey_sent && started.elapsed() > SECOND_HOTKEY_AFTER
            {
                send_hotkey(hwnd);
                second_hotkey_sent = true;
            }
            let run_time = if hook_dll.is_some() {
                HOOKED_RUN_TIME
            } else {
                PLAIN_RUN_TIME
            };
            if started.elapsed() > run_time {
                break;
            }
        }
        report(&format!("done after {frame_number} frames"));
    }
}

#[cfg(windows)]
fn main() {
    window::run();
}

#[cfg(not(windows))]
fn main() {}
