use crate::{Studio,panes::Divider};
use super::{controls::*,icons::{app_logo,Icon},theme::*,theme::rgb};
use gpui::*;

// Capture at the window level: graph/editor hitboxes can occlude ancestor divs.
// This also completes a drag released outside the original splitter or viewport.
pub(super) fn resize_events(owner:WeakEntity<Studio>)->impl IntoElement{
    canvas(|_,_,_|(),move|_,_,window,_|{
        let moved=owner.clone();
        window.on_mouse_event(move|event:&MouseMoveEvent,phase,window,cx|{
            if phase!=DispatchPhase::Capture{return;}
            let handled=moved.update(cx,|this,cx|{
                if let Some(drag)=&mut this.terminal_drag{
                    drag.draft=crate::terminal::dock_height(drag.height-(f32::from(event.position.y)-drag.origin),f32::from(window.viewport_size().height)-70.);cx.notify();return true;
                }
                if !this.panes.dragging(){return false;}
                let width=this.pane_width(window);if this.panes.update(f32::from(event.position.x),width){cx.notify();}true
            }).unwrap_or(false);
            if handled{window.prevent_default();cx.stop_propagation();}
        });
        let released=owner.clone();
        window.on_mouse_event(move|event:&MouseUpEvent,phase,window,cx|{
            if phase!=DispatchPhase::Capture||event.button!=MouseButton::Left{return;}
            let handled=released.update(cx,|this,cx|{
                if let Some(drag)=this.terminal_drag.take(){
                    if drag.problems{this.problems_height=drag.draft;}
                    else{
                        this.terminal_height=drag.draft;
                        let avail=(f32::from(window.viewport_size().height)-70.).max(300.);
                        this.terminal_ratio=(this.terminal_height/avail).clamp(0.15,0.85);
                        this.last_available_height=avail;
                    }
                    cx.notify();return true;
                }
                if !this.panes.dragging(){return false;}
                let width=this.pane_width(window);this.panes.update(f32::from(event.position.x),width);
                this.panes.commit();cx.notify();true
            }).unwrap_or(false);
            if handled{window.prevent_default();cx.stop_propagation();}
        });
    }).absolute().top(px(0.)).left(px(0.)).size_full()
}

// GPUI 0.3.8 zoom() always maximizes on Windows; restore needs SW_RESTORE.
fn toggle_maximize(window:&Window){
    #[cfg(target_os="windows")]{
        use raw_window_handle::{HasWindowHandle,RawWindowHandle};
        #[link(name="user32")] unsafe extern "system"{fn ShowWindowAsync(hwnd:*mut std::ffi::c_void,command:i32)->i32;}
        if let Ok(handle)=HasWindowHandle::window_handle(window){if let RawWindowHandle::Win32(handle)=handle.as_raw(){
            // The handle belongs to this live GPUI window; ShowWindowAsync does not retain Rust memory.
            unsafe{ShowWindowAsync(handle.hwnd.get() as *mut _,if window.is_maximized(){9}else{3});}return;
        }}
    }
    window.zoom_window();
}

impl Studio {
    pub(super) fn titlebar(&self,window:&Window,cx:&mut Context<Self>)->Div{
        let drag=div().id("window-drag").flex_1().min_w(px(0.)).h_full().flex().items_center().gap(px(10.)).window_control_area(WindowControlArea::Drag)
            .child(div().flex_1().min_w(px(0.)).text_center().text_size(px(12.)).font_weight(FontWeight::MEDIUM).text_color(rgb(DIM)).truncate().child(concat!("Skill Studio  ·  ", env!("CARGO_PKG_AUTHORS"))))
            .on_mouse_down(MouseButton::Left,|_,_window,_|{
                #[cfg(not(target_os="windows"))] _window.start_window_move();
            })
            .on_click(|_event,_window,_|{
                #[cfg(not(target_os="windows"))] if _event.click_count()>1{_window.zoom_window();}
            });
        div().h(px(super::menu::TITLE_HEIGHT)).flex_none().pl(px(10.)).flex().items_center().gap(px(2.)).border_b_1().border_color(rgb(BORDER)).bg(rgb(PANEL))
            .child(div().w(px(26.)).flex_none().flex().items_center().child(app_logo().size(px(22.))))
            .child(self.title_menus(cx))
            .child(drag)
            .child(separator())
            .child(icon_button("window-minimize",Icon::Minus,"Minimize window",false,true).w(px(40.)).h_full().rounded(px(0.)).on_click(|_,w,_|w.minimize_window()))
            .child(icon_button("window-maximize",if window.is_maximized(){Icon::Restore}else{Icon::Maximize},if window.is_maximized(){"Restore window"}else{"Maximize window"},false,true).w(px(40.)).h_full().rounded(px(0.)).on_click(|_,w,_|toggle_maximize(w)))
            .child(div().id("window-close").aria_label("Close window · unsaved tabs are protected").group("icon-button").w(px(44.)).h_full().flex_none().flex().items_center().justify_center().bg(rgb(PANEL)).cursor(CursorStyle::Arrow).hover(|s|s.bg(rgb(DANGER)))
                .child(super::icons::icon(Icon::Close).size(px(14.5)).text_color(rgb(MUTED)).group_hover("icon-button",|s|s.text_color(rgb(TEXT))))
                .tooltip(|_,cx|cx.new(|_|Hint("Close window · unsaved tabs are protected".into())).into())
                .on_click(cx.listener(|this,_,w,cx|{if this.request_close(w,cx){w.remove_window();}})))
    }
    pub(super) fn pane_handle(&self,divider:Divider,id:&'static str,cx:&mut Context<Self>)->Stateful<Div>{
        div().id(id).w(px(crate::panes::Panes::HANDLE)).h_full().flex_none().cursor_col_resize().bg(rgb(BORDER)).hover(|s|s.bg(rgb(ACCENT)))
            .on_mouse_down(MouseButton::Left,cx.listener(move|this,event:&MouseDownEvent,_,cx|{
                this.panes.begin(divider,f32::from(event.position.x));cx.stop_propagation();cx.notify();
            }))
    }
}
