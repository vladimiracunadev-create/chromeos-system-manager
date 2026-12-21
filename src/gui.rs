use gtk::{prelude::*,glib,Application,ApplicationWindow,Box as GtkBox,Button,Label,Orientation,ScrolledWindow,Stack,StackSidebar,TextView,MessageDialog,ButtonsType,MessageType,ResponseType};
use chromeos_system_manager as core;
use std::{sync::mpsc,thread,time::Duration};
fn job<F>(view:&TextView,button:&Button,work:F) where F:FnOnce()->String+Send+'static{
    button.set_sensitive(false);view.buffer().set_text("Procesando…");
    let(tx,rx)=mpsc::channel();thread::spawn(move||{let result=work();let _=tx.send(result);});
    let view=view.clone();let button=button.clone();
    glib::timeout_add_local(Duration::from_millis(100),move||match rx.try_recv(){
        Ok(s)=>{view.buffer().set_text(&s);button.set_sensitive(true);glib::ControlFlow::Break}
        Err(mpsc::TryRecvError::Empty)=>glib::ControlFlow::Continue,
        Err(_)=>{view.buffer().set_text("La operación no pudo completarse.");button.set_sensitive(true);glib::ControlFlow::Break}
    });
}
fn page(stack:&Stack,id:&str,title:&str,desc:&str,work:fn()->String)->(GtkBox,TextView,Button){
    let body=GtkBox::new(Orientation::Vertical,12);
    body.set_margin_top(22);body.set_margin_bottom(22);body.set_margin_start(22);body.set_margin_end(22);
    let heading=Label::new(Some(title));heading.add_css_class("title-1");heading.set_xalign(0.0);body.append(&heading);
    let hint=Label::new(Some(desc));hint.set_xalign(0.0);hint.set_wrap(true);body.append(&hint);
    let refresh=Button::with_label("Analizar / actualizar");refresh.add_css_class("suggested-action");refresh.set_halign(gtk::Align::Start);body.append(&refresh);
    let view=TextView::new();view.set_editable(false);view.set_monospace(true);view.set_cursor_visible(false);view.set_wrap_mode(gtk::WrapMode::WordChar);view.set_top_margin(12);view.set_left_margin(12);
    view.buffer().set_text("Pulsa Analizar / actualizar para comenzar.");
    let scroll=ScrolledWindow::builder().vexpand(true).hexpand(true).child(&view).build();body.append(&scroll);
    let v=view.clone();refresh.connect_clicked(move|b|job(&v,b,work));
    stack.add_titled(&body,Some(id),title);
    (body,view,refresh)
}
fn clean_button(container:&GtkBox,view:&TextView,window:&ApplicationWindow,label:&str,action:core::Cleanup){
    let button=Button::with_label(label);button.add_css_class("destructive-action");button.set_halign(gtk::Align::Start);
    let v=view.clone();let w=window.downgrade();
    button.connect_clicked(move|b|{
        let Some(w)=w.upgrade() else{return};
        let dialog=MessageDialog::builder().transient_for(&w).modal(true).message_type(MessageType::Warning).buttons(ButtonsType::None).text("¿Confirmar limpieza irreversible?").secondary_text(action.description()).build();
        dialog.add_button("Cancelar",ResponseType::Cancel);dialog.add_button("Limpiar caché",ResponseType::Accept);dialog.set_default_response(ResponseType::Cancel);
        let view=v.clone();let button=b.clone();
        dialog.connect_response(move|d,response|{d.close();if response==ResponseType::Accept{
            job(&view,&button,move||{let output=action.execute();let logged=core::log(&format!("{} — {}",action.description(),output.lines().next().unwrap_or("Estado desconocido")));format!("{output}\nHistorial: {}",if logged.is_ok(){"guardado"}else{"no se pudo guardar"})});
        }});dialog.present();
    }); container.append(&button);
}
pub fn launch(){
    let app=Application::builder().application_id("io.github.chromeos.SystemManager").build();
    app.connect_activate(|app|{
        let window=ApplicationWindow::builder().application(app).title("ChromeOS System Manager").default_width(1030).default_height(680).build();
        let root=GtkBox::new(Orientation::Vertical,0);
        let header=gtk::HeaderBar::new();let title=Label::new(Some("ChromeOS System Manager"));title.add_css_class("title");header.set_title_widget(Some(&title));window.set_titlebar(Some(&header));
        let info=Label::new(Some("Administración de Debian • Solo recursos visibles desde Linux"));info.set_margin_top(9);info.set_margin_bottom(9);root.append(&info);
        let content=GtkBox::new(Orientation::Horizontal,0);
        let stack=Stack::new();stack.set_hexpand(true);stack.set_vexpand(true);
        let sidebar=StackSidebar::new();sidebar.set_stack(&stack);sidebar.set_width_request(186);content.append(&sidebar);content.append(&stack);root.append(&content);
        let (_,v,b)=page(&stack,"overview","Resumen","Métricas reales del entorno Linux; no del anfitrión completo.",core::overview);
        page(&stack,"proc","Procesos","Procesos visibles, ordenados por memoria RSS. Solo lectura.",core::processes);
        page(&stack,"storage","Almacenamiento","Análisis de HOME limitado a 100.000 entradas y 50 archivos grandes.",core::storage);
        let (p,cv,_)=page(&stack,"cache","Limpieza","Revisa la estimación antes de ejecutar una operación. No se toca el contenido personal.",core::cache);
        clean_button(&p,&cv,&window,"Podar caché uv",core::Cleanup::Uv);
        clean_button(&p,&cv,&window,"Vaciar caché pip",core::Cleanup::Pip);
        page(&stack,"packages","Paquetes","Inventario, comprobaciones y simulaciones APT; no modifica paquetes.",core::packages);
        page(&stack,"network","Red","Interfaces, rutas y puertos locales visibles.",core::network);
        page(&stack,"development","Desarrollo","Localización de herramientas en PATH. No envía datos.",core::development);
        page(&stack,"health","Diagnóstico","Permisos, servicios fallidos y auditoría de paquetes.",core::health);
        page(&stack,"history","Historial","Últimas acciones de limpieza registradas localmente.",core::history);
        window.set_child(Some(&root));window.present();job(&v,&b,core::overview);
    });
    app.run();
}
