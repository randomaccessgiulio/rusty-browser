#![allow(unsafe_op_in_unsafe_fn)]

use crate::make_target;
use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_ulong, c_void};
use std::mem;
use std::ptr;

type Widget = c_void;
type Callback = Option<unsafe extern "C" fn()>;
type ClosureNotify = Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>;

const GTK_WINDOW_TOPLEVEL: c_int = 0;
const GTK_ORIENTATION_HORIZONTAL: c_int = 0;
const GTK_ORIENTATION_VERTICAL: c_int = 1;
const WEBKIT_LOAD_STARTED: c_int = 0;
const WEBKIT_LOAD_REDIRECTED: c_int = 1;
const WEBKIT_LOAD_COMMITTED: c_int = 2;
const WEBKIT_LOAD_FINISHED: c_int = 3;
const WEBKIT_CACHE_MODEL_DOCUMENT_VIEWER: c_int = 0;
const WEBKIT_HARDWARE_ACCELERATION_POLICY_ON_DEMAND: c_int = 0;
const WEBKIT_MEMORY_LIMIT_MB: c_uint = 512;
const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: c_uint = 600;
const TRACKER_HOSTS: &[&str] = &[
    "doubleclick.net",
    "google-analytics.com",
    "googletagmanager.com",
    "googlesyndication.com",
    "facebook.net",
    "connect.facebook.net",
    "analytics.twitter.com",
    "ads-twitter.com",
    "scorecardresearch.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "clarity.ms",
    "adnxs.com",
    "taboola.com",
    "outbrain.com",
    "quantserve.com",
    "criteo.com",
    "bat.bing.com",
    "adsrvr.org",
    "rubiconproject.com",
    "pubmatic.com",
    "demdex.net",
    "tealiumiq.com",
];

#[link(name = "libgtk-3.so.0", modifiers = "+verbatim")]
unsafe extern "C" {
    fn gtk_init_check(argc: *mut c_int, argv: *mut *mut *mut c_char) -> c_int;
    fn gtk_window_new(window_type: c_int) -> *mut Widget;
    fn gtk_window_set_title(window: *mut Widget, title: *const c_char);
    fn gtk_window_set_icon_name(window: *mut Widget, name: *const c_char);
    fn gtk_window_set_default_size(window: *mut Widget, width: c_int, height: c_int);
    fn gtk_window_set_position(window: *mut Widget, position: c_int);
    fn gtk_container_add(container: *mut Widget, widget: *mut Widget);
    fn gtk_box_new(orientation: c_int, spacing: c_int) -> *mut Widget;
    fn gtk_box_pack_start(
        box_: *mut Widget,
        child: *mut Widget,
        expand: c_int,
        fill: c_int,
        padding: c_uint,
    );
    fn gtk_button_new_with_label(label: *const c_char) -> *mut Widget;
    fn gtk_combo_box_text_new() -> *mut Widget;
    fn gtk_combo_box_text_append_text(combo_box: *mut Widget, text: *const c_char);
    fn gtk_combo_box_set_active(combo_box: *mut Widget, index: c_int);
    fn gtk_combo_box_get_active(combo_box: *mut Widget) -> c_int;
    fn gtk_entry_new() -> *mut Widget;
    fn gtk_entry_set_text(entry: *mut Widget, text: *const c_char);
    fn gtk_entry_get_text(entry: *mut Widget) -> *const c_char;
    fn gtk_entry_set_placeholder_text(entry: *mut Widget, text: *const c_char);
    fn gtk_label_new(text: *const c_char) -> *mut Widget;
    fn gtk_label_set_text(label: *mut Widget, text: *const c_char);
    fn gtk_label_set_xalign(label: *mut Widget, xalign: f32);
    fn gtk_button_set_label(button: *mut Widget, label: *const c_char);
    fn gtk_widget_set_hexpand(widget: *mut Widget, expand: c_int);
    fn gtk_widget_set_vexpand(widget: *mut Widget, expand: c_int);
    fn gtk_widget_set_sensitive(widget: *mut Widget, sensitive: c_int);
    fn gtk_widget_set_margin_start(widget: *mut Widget, margin: c_int);
    fn gtk_widget_set_margin_end(widget: *mut Widget, margin: c_int);
    fn gtk_widget_set_margin_top(widget: *mut Widget, margin: c_int);
    fn gtk_widget_set_margin_bottom(widget: *mut Widget, margin: c_int);
    fn gtk_widget_set_size_request(widget: *mut Widget, width: c_int, height: c_int);
    fn gtk_widget_set_name(widget: *mut Widget, name: *const c_char);
    fn gtk_widget_set_tooltip_text(widget: *mut Widget, text: *const c_char);
    fn gtk_widget_grab_focus(widget: *mut Widget) -> c_int;
    fn gtk_widget_show_all(widget: *mut Widget);
    fn gtk_css_provider_new() -> *mut c_void;
    fn gtk_css_provider_load_from_data(
        provider: *mut c_void,
        data: *const c_char,
        length: isize,
        error: *mut *mut c_void,
    ) -> c_int;
    fn gtk_style_context_add_provider_for_screen(
        screen: *mut c_void,
        provider: *mut c_void,
        priority: c_uint,
    );
    fn gtk_style_context_remove_provider_for_screen(screen: *mut c_void, provider: *mut c_void);
    fn gtk_main();
    fn gtk_main_quit();
}

#[link(name = "libgdk-3.so.0", modifiers = "+verbatim")]
unsafe extern "C" {
    fn gdk_screen_get_default() -> *mut c_void;
}

#[link(name = "libwebkit2gtk-4.1.so.0", modifiers = "+verbatim")]
unsafe extern "C" {
    fn webkit_web_context_get_type() -> usize;
    fn webkit_web_context_set_cache_model(context: *mut c_void, cache_model: c_int);
    fn webkit_web_view_new_with_context(context: *mut c_void) -> *mut Widget;
    fn webkit_web_view_load_uri(web_view: *mut Widget, uri: *const c_char);
    fn webkit_web_view_get_uri(web_view: *mut Widget) -> *const c_char;
    fn webkit_web_view_get_title(web_view: *mut Widget) -> *const c_char;
    fn webkit_web_view_get_settings(web_view: *mut Widget) -> *mut c_void;
    fn webkit_web_view_can_go_back(web_view: *mut Widget) -> c_int;
    fn webkit_web_view_go_back(web_view: *mut Widget);
    fn webkit_web_view_can_go_forward(web_view: *mut Widget) -> c_int;
    fn webkit_web_view_go_forward(web_view: *mut Widget);
    fn webkit_web_view_reload(web_view: *mut Widget);
    fn webkit_uri_request_get_uri(request: *mut c_void) -> *const c_char;
    fn webkit_uri_request_set_uri(request: *mut c_void, uri: *const c_char);
    fn webkit_settings_set_enable_javascript(settings: *mut c_void, enabled: c_int);
    fn webkit_settings_set_enable_webgl(settings: *mut c_void, enabled: c_int);
    fn webkit_settings_set_enable_page_cache(settings: *mut c_void, enabled: c_int);
    fn webkit_settings_set_hardware_acceleration_policy(settings: *mut c_void, policy: c_int);
    fn webkit_memory_pressure_settings_new() -> *mut c_void;
    fn webkit_memory_pressure_settings_free(settings: *mut c_void);
    fn webkit_memory_pressure_settings_set_memory_limit(settings: *mut c_void, memory_limit: c_uint);
    fn webkit_memory_pressure_settings_set_poll_interval(settings: *mut c_void, seconds: f64);
    fn webkit_memory_pressure_settings_set_conservative_threshold(settings: *mut c_void, value: f64);
    fn webkit_memory_pressure_settings_set_strict_threshold(settings: *mut c_void, value: f64);
    fn webkit_memory_pressure_settings_set_kill_threshold(settings: *mut c_void, value: f64);
    fn webkit_website_data_manager_new_ephemeral() -> *mut c_void;
    fn webkit_website_data_manager_set_memory_pressure_settings(settings: *mut c_void);
    fn webkit_download_cancel(download: *mut c_void);
}

#[link(name = "libgobject-2.0.so.0", modifiers = "+verbatim")]
unsafe extern "C" {
    fn g_object_new(object_type: usize, first_property_name: *const c_char, ...) -> *mut c_void;
    fn g_object_unref(object: *mut c_void);
    fn g_signal_connect_data(
        instance: *mut c_void,
        detailed_signal: *const c_char,
        c_handler: Callback,
        data: *mut c_void,
        destroy_data: ClosureNotify,
        connect_flags: c_uint,
    ) -> c_ulong;
}

struct Ui {
    window: *mut Widget,
    web_context: *mut c_void,
    address: *mut Widget,
    web_view: *mut Widget,
    status: *mut Widget,
    theme_selector: *mut Widget,
    tracker_toggle: *mut Widget,
    tracker_count: *mut Widget,
    site_exception: *mut Widget,
    tracker_protection_enabled: bool,
    blocked_tracker_requests: u32,
    allowed_sites: Vec<String>,
    css_provider: *mut c_void,
    screen: *mut c_void,
    custom_theme_active: bool,
}

pub(crate) fn run() -> Result<(), String> {
    unsafe {
        if gtk_init_check(ptr::null_mut(), ptr::null_mut()) == 0 {
            return Err("non è disponibile una sessione grafica GTK".to_owned());
        }

        let window = gtk_window_new(GTK_WINDOW_TOPLEVEL);
        if window.is_null() {
            return Err("non riesco a creare la finestra".to_owned());
        }
        let title = cstring("Rusty Browser");
        gtk_window_set_title(window, title.as_ptr());
        let icon_name = cstring("rusty-browser");
        gtk_window_set_icon_name(window, icon_name.as_ptr());
        gtk_window_set_default_size(window, 1200, 820);
        gtk_window_set_position(window, 1);

        let root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
        let toolbar = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
        let back = button("‹", "Indietro");
        let forward = button("›", "Avanti");
        let reload = button("↻", "Ricarica");
        let address = gtk_entry_new();
        let placeholder = cstring("Indirizzo web o ricerca");
        gtk_entry_set_placeholder_text(address, placeholder.as_ptr());
        gtk_widget_set_hexpand(address, 1);
        let go = button("Vai", "Apri indirizzo");

        let theme_selector = gtk_combo_box_text_new();
        for label in ["Sistema", "Chiaro", "Scuro"] {
            let label = cstring(label);
            gtk_combo_box_text_append_text(theme_selector, label.as_ptr());
        }
        gtk_combo_box_set_active(theme_selector, 0);
        gtk_widget_set_size_request(theme_selector, 96, 28);
        let theme_tooltip = cstring("Tema dell'interfaccia");
        gtk_widget_set_tooltip_text(theme_selector, theme_tooltip.as_ptr());

        let tracker_toggle = button("Tracker ON", "Blocca o consenti i tracker conosciuti");
        let tracker_count = gtk_label_new(cstring("Richieste: 0").as_ptr());
        let tracker_count_tooltip = cstring("Richieste verso tracker bloccate nella pagina corrente");
        gtk_widget_set_tooltip_text(tracker_count, tracker_count_tooltip.as_ptr());
        let site_exception = button("Consenti sito", "Consenti i tracker per il sito corrente fino alla chiusura");

        for widget in [
            back,
            forward,
            reload,
            address,
            go,
            theme_selector,
            tracker_toggle,
            tracker_count,
            site_exception,
        ] {
            gtk_box_pack_start(toolbar, widget, if widget == address { 1 } else { 0 }, 1, 0);
        }
        for (widget, width) in [
            (back, 34),
            (forward, 34),
            (reload, 34),
            (go, 48),
            (theme_selector, 96),
            (tracker_toggle, 92),
            (tracker_count, 88),
            (site_exception, 112),
        ] {
            gtk_widget_set_size_request(widget, width, 28);
        }
        gtk_widget_set_margin_start(toolbar, 5);
        gtk_widget_set_margin_end(toolbar, 5);
        gtk_widget_set_margin_top(toolbar, 5);
        gtk_widget_set_margin_bottom(toolbar, 5);
        let toolbar_name = cstring("browser-toolbar");
        gtk_widget_set_name(toolbar, toolbar_name.as_ptr());

        let web_context = ephemeral_memory_limited_web_context();
        if web_context.is_null() {
            return Err("non riesco a creare il contesto WebKitGTK".to_owned());
        }
        connect(
            web_context,
            "download-started",
            on_download_started as *const (),
            ptr::null_mut(),
        );
        webkit_web_context_set_cache_model(web_context, WEBKIT_CACHE_MODEL_DOCUMENT_VIEWER);

        let web_view = webkit_web_view_new_with_context(web_context);
        if web_view.is_null() {
            g_object_unref(web_context);
            return Err("il motore WebKitGTK non è disponibile".to_owned());
        }
        gtk_widget_set_hexpand(web_view, 1);
        gtk_widget_set_vexpand(web_view, 1);

        let status_text = cstring("Pronto — inserisci un indirizzo o una ricerca");
        let status = gtk_label_new(status_text.as_ptr());
        gtk_label_set_xalign(status, 0.0);
        gtk_widget_set_margin_start(status, 10);
        gtk_widget_set_margin_end(status, 10);
        gtk_widget_set_margin_top(status, 5);
        gtk_widget_set_margin_bottom(status, 5);

        let css_provider = gtk_css_provider_new();
        let screen = gdk_screen_get_default();

        gtk_box_pack_start(root, toolbar, 0, 1, 0);
        gtk_box_pack_start(root, web_view, 1, 1, 0);
        gtk_box_pack_start(root, status, 0, 1, 0);
        gtk_container_add(window, root);

        let settings = webkit_web_view_get_settings(web_view);
        if !settings.is_null() {
            webkit_settings_set_enable_javascript(settings, 1);
            webkit_settings_set_enable_webgl(settings, 0);
            webkit_settings_set_enable_page_cache(settings, 0);
            webkit_settings_set_hardware_acceleration_policy(
                settings,
                WEBKIT_HARDWARE_ACCELERATION_POLICY_ON_DEMAND,
            );
        }

        let mut ui = Box::new(Ui {
            window,
            web_context,
            address,
            web_view,
            status,
            theme_selector,
            tracker_toggle,
            tracker_count,
            site_exception,
            tracker_protection_enabled: true,
            blocked_tracker_requests: 0,
            allowed_sites: Vec::new(),
            css_provider,
            screen,
            custom_theme_active: false,
        });
        let user_data = (&mut *ui as *mut Ui).cast::<c_void>();

        connect(window, "destroy", on_destroy as *const (), ptr::null_mut());
        connect(go, "clicked", on_go as *const (), user_data);
        connect(address, "activate", on_go as *const (), user_data);
        connect(back, "clicked", on_back as *const (), user_data);
        connect(forward, "clicked", on_forward as *const (), user_data);
        connect(reload, "clicked", on_reload as *const (), user_data);
        connect(
            tracker_toggle,
            "clicked",
            on_tracker_toggle as *const (),
            user_data,
        );
        connect(
            site_exception,
            "clicked",
            on_site_exception as *const (),
            user_data,
        );
        connect(
            theme_selector,
            "changed",
            on_theme_changed as *const (),
            user_data,
        );
        connect(
            web_view,
            "load-changed",
            on_load_changed as *const (),
            user_data,
        );
        connect(
            web_view,
            "load-failed",
            on_load_failed as *const (),
            user_data,
        );
        connect(
            web_view,
            "resource-load-started",
            on_resource_load_started as *const (),
            user_data,
        );

        update_tracker_controls(&ui);
        gtk_widget_show_all(window);
        gtk_widget_grab_focus(address);
        gtk_main();
        if ui.custom_theme_active && !ui.screen.is_null() && !ui.css_provider.is_null() {
            gtk_style_context_remove_provider_for_screen(ui.screen, ui.css_provider);
        }
        if !ui.css_provider.is_null() {
            g_object_unref(ui.css_provider);
        }
        g_object_unref(ui.web_context);
        drop(ui);
    }
    Ok(())
}

unsafe fn ephemeral_memory_limited_web_context() -> *mut c_void {
    let settings = webkit_memory_pressure_settings_new();
    if settings.is_null() {
        return ptr::null_mut();
    }

    // WebKit uses these thresholds to reclaim caches and other disposable data
    // before memory pressure becomes critical. A zero kill threshold keeps it
    // from terminating a page just because it crossed the configured budget.
    webkit_memory_pressure_settings_set_memory_limit(settings, WEBKIT_MEMORY_LIMIT_MB);
    webkit_memory_pressure_settings_set_poll_interval(settings, 20.0);
    webkit_memory_pressure_settings_set_conservative_threshold(settings, 0.65);
    webkit_memory_pressure_settings_set_strict_threshold(settings, 0.85);
    webkit_memory_pressure_settings_set_kill_threshold(settings, 0.0);

    // The setting must be installed before a WebsiteDataManager is created so
    // the WebKit network process also receives it.
    webkit_website_data_manager_set_memory_pressure_settings(settings);

    // An ephemeral manager keeps cookies, site storage and cache out of the
    // persistent profile. Its contents disappear when the browser closes.
    let manager = webkit_website_data_manager_new_ephemeral();
    if manager.is_null() {
        webkit_memory_pressure_settings_free(settings);
        return ptr::null_mut();
    }

    let memory_property = cstring("memory-pressure-settings");
    let manager_property = cstring("website-data-manager");
    let context = g_object_new(
        webkit_web_context_get_type(),
        memory_property.as_ptr(),
        settings,
        manager_property.as_ptr(),
        manager,
        ptr::null::<c_char>(),
    );

    webkit_memory_pressure_settings_free(settings);
    g_object_unref(manager);
    context
}

unsafe extern "C" fn on_download_started(
    _context: *mut Widget,
    download: *mut c_void,
    _user_data: *mut c_void,
) {
    // Downloads would create files outside WebKit's temporary profile.
    webkit_download_cancel(download);
}

unsafe fn button(label: &str, tooltip: &str) -> *mut Widget {
    let label = cstring(label);
    let button = gtk_button_new_with_label(label.as_ptr());
    let tooltip = cstring(tooltip);
    gtk_widget_set_tooltip_text(button, tooltip.as_ptr());
    button
}

unsafe fn connect(
    instance: *mut Widget,
    signal: &str,
    callback: *const (),
    user_data: *mut c_void,
) {
    let signal = cstring(signal);
    let callback: unsafe extern "C" fn() = mem::transmute(callback);
    g_signal_connect_data(
        instance.cast(),
        signal.as_ptr(),
        Some(callback),
        user_data,
        None,
        0,
    );
}

unsafe extern "C" fn on_destroy(_widget: *mut Widget, _user_data: *mut c_void) {
    gtk_main_quit();
}

unsafe extern "C" fn on_go(_widget: *mut Widget, user_data: *mut c_void) {
    let ui = &mut *user_data.cast::<Ui>();
    let input = gtk_entry_get_text(ui.address);
    if input.is_null() {
        return;
    }
    let input = CStr::from_ptr(input).to_string_lossy().trim().to_owned();
    if input.is_empty() {
        set_status(ui, "Inserisci un indirizzo o una ricerca");
        return;
    }
    let target = make_target(&input);
    let address = cstring(&target);
    gtk_entry_set_text(ui.address, address.as_ptr());
    set_status(ui, &format!("Caricamento di {target}…"));
    webkit_web_view_load_uri(ui.web_view, address.as_ptr());
}

unsafe extern "C" fn on_back(_widget: *mut Widget, user_data: *mut c_void) {
    let ui = &mut *user_data.cast::<Ui>();
    if webkit_web_view_can_go_back(ui.web_view) != 0 {
        webkit_web_view_go_back(ui.web_view);
    }
}

unsafe extern "C" fn on_forward(_widget: *mut Widget, user_data: *mut c_void) {
    let ui = &mut *user_data.cast::<Ui>();
    if webkit_web_view_can_go_forward(ui.web_view) != 0 {
        webkit_web_view_go_forward(ui.web_view);
    }
}

unsafe extern "C" fn on_reload(_widget: *mut Widget, user_data: *mut c_void) {
    let ui = &mut *user_data.cast::<Ui>();
    webkit_web_view_reload(ui.web_view);
}

unsafe extern "C" fn on_tracker_toggle(_widget: *mut Widget, user_data: *mut c_void) {
    let ui = &mut *user_data.cast::<Ui>();
    ui.tracker_protection_enabled = !ui.tracker_protection_enabled;
    update_tracker_controls(ui);
    if ui.tracker_protection_enabled {
        set_status(ui, "Blocco dei tracker attivato");
    } else {
        set_status(ui, "Blocco dei tracker disattivato");
    }
}

unsafe extern "C" fn on_site_exception(_widget: *mut Widget, user_data: *mut c_void) {
    let ui = &mut *user_data.cast::<Ui>();
    let Some(host) = current_page_host(ui) else {
        set_status(ui, "Apri prima un sito per modificare l'eccezione");
        return;
    };

    if let Some(position) = ui.allowed_sites.iter().position(|site| site == &host) {
        ui.allowed_sites.remove(position);
        set_status(ui, &format!("Blocco tracker riattivato per {host}"));
    } else {
        ui.allowed_sites.push(host.clone());
        set_status(ui, &format!("Tracker consentiti per {host} fino alla chiusura"));
    }
    update_tracker_controls(ui);
}

unsafe extern "C" fn on_resource_load_started(
    web_view: *mut Widget,
    _resource: *mut c_void,
    request: *mut c_void,
    user_data: *mut c_void,
) {
    let ui = &mut *user_data.cast::<Ui>();
    if !ui.tracker_protection_enabled {
        return;
    }

    let request_uri = webkit_uri_request_get_uri(request);
    if request_uri.is_null() {
        return;
    }
    let request_uri = CStr::from_ptr(request_uri).to_string_lossy().into_owned();
    let Some(request_host) = host_from_uri(&request_uri) else {
        return;
    };

    // Keep direct navigation to a tracker domain possible; filter its embedded
    // requests instead. The request URI is still mutable at this signal.
    let page_uri = webkit_web_view_get_uri(web_view);
    let page_uri = if page_uri.is_null() {
        String::new()
    } else {
        CStr::from_ptr(page_uri).to_string_lossy().into_owned()
    };
    if request_uri == page_uri {
        return;
    }

    let page_host = host_from_uri(&page_uri);
    if let Some(page_host) = page_host.as_deref() {
        if ui.allowed_sites.iter().any(|site| site == page_host)
            || host_matches_domain(&request_host, page_host)
        {
            return;
        }
    }
    if !is_known_tracker_host(&request_host) {
        return;
    }

    let blocked_uri = cstring("about:blank");
    webkit_uri_request_set_uri(request, blocked_uri.as_ptr());
    ui.blocked_tracker_requests = ui.blocked_tracker_requests.saturating_add(1);
    update_tracker_controls(ui);
    set_status(
        ui,
        &format!(
            "Richieste tracker bloccate: {}",
            ui.blocked_tracker_requests
        ),
    );
}

unsafe fn update_tracker_controls(ui: &Ui) {
    let toggle_label = cstring(if ui.tracker_protection_enabled {
        "Tracker ON"
    } else {
        "Tracker OFF"
    });
    gtk_button_set_label(ui.tracker_toggle, toggle_label.as_ptr());

    let count_label = cstring(&format!("Richieste: {}", ui.blocked_tracker_requests));
    gtk_label_set_text(ui.tracker_count, count_label.as_ptr());

    let site_label = current_page_host(ui)
        .map(|host| {
            if ui.allowed_sites.iter().any(|site| site == &host) {
                "Tracker consentiti"
            } else {
                "Consenti sito"
            }
        })
        .unwrap_or("Consenti sito");
    let site_label = cstring(site_label);
    gtk_button_set_label(ui.site_exception, site_label.as_ptr());
    gtk_widget_set_sensitive(
        ui.site_exception,
        if current_page_host(ui).is_some() { 1 } else { 0 },
    );
}

unsafe fn current_page_host(ui: &Ui) -> Option<String> {
    let uri = webkit_web_view_get_uri(ui.web_view);
    if uri.is_null() {
        return None;
    }
    host_from_uri(&CStr::from_ptr(uri).to_string_lossy())
}

fn host_from_uri(uri: &str) -> Option<String> {
    let scheme_end = uri.find("://")?;
    let authority = uri[scheme_end + 3..]
        .split(['/', '?', '#'])
        .next()?
        .rsplit('@')
        .next()?;
    let host = if authority.starts_with('[') {
        authority.strip_prefix('[')?.split(']').next()?
    } else {
        authority.split(':').next()?
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    (!host.is_empty()).then_some(host)
}

fn host_matches_domain(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

fn is_known_tracker_host(host: &str) -> bool {
    TRACKER_HOSTS
        .iter()
        .any(|domain| host_matches_domain(host, domain))
}

unsafe extern "C" fn on_theme_changed(_widget: *mut Widget, user_data: *mut c_void) {
    let ui = &mut *user_data.cast::<Ui>();
    match gtk_combo_box_get_active(ui.theme_selector) {
        1 => apply_theme(ui, Theme::Light),
        2 => apply_theme(ui, Theme::Dark),
        _ => apply_theme(ui, Theme::System),
    }
}

#[derive(Clone, Copy)]
enum Theme {
    System,
    Light,
    Dark,
}

unsafe fn apply_theme(ui: &mut Ui, theme: Theme) {
    if ui.css_provider.is_null() || ui.screen.is_null() {
        return;
    }

    let css = match theme {
        Theme::System => {
            if ui.custom_theme_active {
                gtk_style_context_remove_provider_for_screen(ui.screen, ui.css_provider);
                ui.custom_theme_active = false;
            }
            return;
        }
        Theme::Light => LIGHT_THEME_CSS,
        Theme::Dark => DARK_THEME_CSS,
    };
    let css = cstring(css);
    if gtk_css_provider_load_from_data(ui.css_provider, css.as_ptr(), -1, ptr::null_mut()) == 0 {
        return;
    }
    if !ui.custom_theme_active {
        gtk_style_context_add_provider_for_screen(
            ui.screen,
            ui.css_provider,
            GTK_STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        ui.custom_theme_active = true;
    }
}

const LIGHT_THEME_CSS: &str = r#"
window { background-color: #f4f5f7; color: #202124; }
#browser-toolbar { background-color: #e9eaed; }
button, entry, combobox, combobox button {
    color: #202124;
    background-image: none;
    background-color: #ffffff;
    border: 1px solid #c5c8ce;
    border-radius: 4px;
}
button { padding: 4px 8px; }
button:hover, combobox button:hover { background-color: #f1f3f4; }
entry { padding: 5px 8px; }
label { color: #202124; }
"#;

const DARK_THEME_CSS: &str = r#"
window { background-color: #202124; color: #e8eaed; }
#browser-toolbar { background-color: #292a2d; }
button, entry, combobox, combobox button {
    color: #e8eaed;
    background-image: none;
    background-color: #35363a;
    border: 1px solid #5f6368;
    border-radius: 4px;
}
button { padding: 4px 8px; }
button:hover, combobox button:hover { background-color: #45464b; }
entry { padding: 5px 8px; }
label { color: #e8eaed; }
"#;

unsafe extern "C" fn on_load_changed(
    web_view: *mut Widget,
    load_event: c_int,
    user_data: *mut c_void,
) {
    let ui = &mut *user_data.cast::<Ui>();
    if matches!(
        load_event,
        WEBKIT_LOAD_STARTED | WEBKIT_LOAD_REDIRECTED | WEBKIT_LOAD_COMMITTED | WEBKIT_LOAD_FINISHED
    ) {
        let uri = webkit_web_view_get_uri(web_view);
        if !uri.is_null() {
            gtk_entry_set_text(ui.address, uri);
        }
    }
    match load_event {
        WEBKIT_LOAD_STARTED => {
            ui.blocked_tracker_requests = 0;
            update_tracker_controls(ui);
            set_status(ui, "Caricamento pagina…");
        }
        WEBKIT_LOAD_FINISHED => {
            let page_title = webkit_web_view_get_title(web_view);
            if !page_title.is_null() {
                let page_title = CStr::from_ptr(page_title).to_string_lossy();
                let title = cstring(&format!("{page_title} — Rusty Browser"));
                gtk_window_set_title(ui.window, title.as_ptr());
            }
            set_status(
                ui,
                &format!(
                "Pagina caricata — {} richieste tracker bloccate",
                    ui.blocked_tracker_requests
                ),
            );
        }
        _ => {}
    }
    update_tracker_controls(ui);
}

unsafe extern "C" fn on_load_failed(
    _web_view: *mut Widget,
    _load_event: c_int,
    failing_uri: *const c_char,
    _error: *mut c_void,
    user_data: *mut c_void,
) -> c_int {
    let ui = &mut *user_data.cast::<Ui>();
    let uri = if failing_uri.is_null() {
        "la pagina".to_owned()
    } else {
        CStr::from_ptr(failing_uri).to_string_lossy().into_owned()
    };
    set_status(ui, &format!("Impossibile caricare {uri}"));
    0
}

unsafe fn set_status(ui: &Ui, message: &str) {
    let message = cstring(message);
    gtk_label_set_text(ui.status, message.as_ptr());
}

fn cstring(text: &str) -> CString {
    CString::new(text.replace('\0', "�")).expect("NUL bytes were replaced")
}
