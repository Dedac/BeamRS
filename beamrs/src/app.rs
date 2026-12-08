use std::time::Duration;

use leptos::{ev, html, prelude::*, task::spawn_local};
use leptos_dom::helpers::set_timeout;
use leptos_meta::*;
use leptos_router::{
    components::{Route, Router, Routes, A},
    hooks::{use_location, use_navigate, use_params_map},
    path,
};

use crate::{
    client,
    domain::{FeedPage, Frequency, Ray, User, MAX_RAY_TEXT_LEN},
    locale::{current_locale, Locale},
    messages::Messages,
};

fn messages() -> &'static Messages {
    expect_context::<Locale>().messages()
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum IdentityState {
    Loading,
    Ready(User),
    Error(String),
}

#[derive(Clone)]
enum FeedKind {
    Frequency(i32),
    Authored(String),
    Prismed(String),
}

async fn fetch_feed_page(feed: FeedKind, cursor: Option<String>) -> Result<FeedPage, String> {
    match feed {
        FeedKind::Frequency(frequency_id) => {
            client::list_frequency_rays(frequency_id, cursor).await
        }
        FeedKind::Authored(username) => client::list_authored_rays(&username, cursor).await,
        FeedKind::Prismed(username) => client::list_prismed_rays(&username, cursor).await,
    }
}

#[derive(Clone, Copy)]
struct ToastContext {
    state: RwSignal<Option<(String, bool)>>,
}

impl ToastContext {
    fn show(self, message: impl Into<String>, is_error: bool) {
        self.state.set(Some((message.into(), is_error)));
        let state = self.state;
        set_timeout(move || state.set(None), Duration::from_millis(3500));
    }
}

#[derive(Clone, Copy)]
struct FrequencyCreationContext {
    expanded: RwSignal<bool>,
    focus_requested: RwSignal<bool>,
}

impl FrequencyCreationContext {
    fn trigger(self) {
        self.expanded.set(true);
        self.focus_requested.set(true);
    }
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    let lang = current_locale().code();
    view! {
        <!DOCTYPE html>
        <html lang=lang>
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let locale = current_locale();
    provide_context(locale);
    let m = locale.messages();

    let identity = RwSignal::new(IdentityState::Loading);
    let toast = ToastContext {
        state: RwSignal::new(None),
    };
    let frequency_creation = FrequencyCreationContext {
        expanded: RwSignal::new(false),
        focus_requested: RwSignal::new(false),
    };
    provide_context(identity);
    provide_context(toast);
    provide_context(frequency_creation);

    Effect::new(move |_| {
        spawn_local(async move {
            match client::load_identity().await {
                Ok(user) => identity.set(IdentityState::Ready(user)),
                Err(error) => identity.set(IdentityState::Error(error)),
            }
        });
    });

    view! {
        <Stylesheet id="leptos" href="/pkg/beamrs.css"/>
        <Title text="BeamRS"/>
        <Meta name="description" content=m.description/>
        <Router>
            <a class="skip-link" href="#main-content">{m.skip}</a>
            <SiteHeader/>
            <div class="app-layout">
                <Sidebar/>
                <main id="main-content" class="main-content">
                    <div class="content-frame">
                        <Routes fallback=|| view! { <NotFoundPage/> }.into_view()>
                            <Route path=path!("") view=HomePage/>
                            <Route path=path!("/settings") view=SettingsPage/>
                            <Route path=path!("/frequency/:frequency_id") view=FrequencyPage/>
                            <Route path=path!("/user/:username") view=UserPage/>
                        </Routes>
                    </div>
                </main>
            </div>
            <Toast/>
        </Router>
    }
}

#[component]
fn SiteHeader() -> impl IntoView {
    let m = messages();
    let location = use_location();
    let identity = expect_context::<RwSignal<IdentityState>>();
    let profile_path = move || match identity.get() {
        IdentityState::Ready(user) => format!("/user/{}", user.username),
        _ => "/settings".to_string(),
    };

    view! {
        <header class="site-header">
            <A href="/" attr:class="brand" attr:aria-label=m.brand_home>
                <span class="brand-mark" aria-hidden="true">"◭"</span>
                <span>"BEAM"</span>
                <small>"RS"</small>
            </A>
            <p class="tagline">{m.tagline}</p>
            <nav class="top-nav" aria-label=m.nav>
                <A
                    href="/"
                    attr:class=move || if location.pathname.get() == "/" { "active" } else { "" }
                >
                    {m.home}
                </A>
                <A
                    href="/settings"
                    attr:class=move || {
                        if location.pathname.get() == "/settings" { "active" } else { "" }
                    }
                >
                    {m.settings}
                </A>
                <A href=profile_path attr:id="my-profile-link">{m.profile}</A>
            </nav>
        </header>
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    let m = messages();
    let frequencies = LocalResource::new(client::list_frequencies);
    let name = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let status = RwSignal::new(None::<(String, bool)>);
    let navigate = use_navigate();
    let frequency_creation = expect_context::<FrequencyCreationContext>();
    let name_input = NodeRef::<html::Input>::new();

    Effect::new(move |_| {
        if frequency_creation.focus_requested.get() {
            frequency_creation.focus_requested.set(false);
            if let Some(input) = name_input.get() {
                let _ = input.focus();
                input.select();
            }
        }
    });

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if pending.get_untracked() {
            return;
        }
        pending.set(true);
        status.set(Some((m.creating.to_string(), false)));
        let requested_name = name.get_untracked();
        let navigate = navigate.clone();
        spawn_local(async move {
            match client::create_frequency(requested_name).await {
                Ok(frequency) => {
                    name.set(String::new());
                    status.set(None);
                    frequencies.refetch();
                    navigate(&format!("/frequency/{}", frequency.id), Default::default());
                }
                Err(error) => status.set(Some((error, true))),
            }
            pending.set(false);
        });
    };

    view! {
        <aside class="sidebar" aria-label=m.frequency_nav>
            <div class="sidebar-heading">
                <h2>{m.frequencies}</h2>
                <span class="live-dot" aria-hidden="true"></span>
            </div>
            <nav class="frequency-list">
                {move || match frequencies.get() {
                    None => view! { <span class="loading-state">{m.tuning}</span> }.into_any(),
                    Some(Err(error)) => {
                        view! { <span class="inline-error">{error}</span> }.into_any()
                    }
                    Some(Ok(items)) if items.is_empty() => {
                        view! { <span class="loading-state">{m.no_frequencies}</span> }
                            .into_any()
                    }
                    Some(Ok(items)) => {
                        view! {
                            <For
                                each=move || items.clone()
                                key=|frequency| frequency.id
                                children=move |frequency: Frequency| {
                                    view! {
                                        <A href=format!("/frequency/{}", frequency.id)>
                                            <span aria-hidden="true">"#"</span>
                                            {frequency.name}
                                        </A>
                                    }
                                }
                            />
                        }
                        .into_any()
                    }
                }}
            </nav>
            <form
                id="frequency-creation-form"
                class=move || {
                    if frequency_creation.expanded.get() { "compact-form visible" } else { "compact-form" }
                }
                on:submit=submit
            >
                <label for="frequency-name">{m.new_frequency}</label>
                <div class="input-row">
                    <input
                        id="frequency-name"
                        name="name"
                        maxlength="60"
                        placeholder=m.frequency_hint
                        required
                        node_ref=name_input
                        prop:value=move || name.get()
                        on:input=move |event| name.set(event_target_value(&event))
                    />
                    <button type="submit" aria-label=m.create_frequency disabled=move || pending.get()>
                        "+"
                    </button>
                </div>
                <FormStatus status/>
            </form>
            <IdentityCard/>
        </aside>
    }
}

#[component]
fn IdentityCard() -> impl IntoView {
    let m = messages();
    let identity = expect_context::<RwSignal<IdentityState>>();
    view! {
        <div class="identity-card">
            <span>{m.transmitting_as}</span>
            <strong>
                {move || match identity.get() {
                    IdentityState::Loading => m.connecting.to_string(),
                    IdentityState::Ready(user) => user.username,
                    IdentityState::Error(_) => m.offline.to_string(),
                }}
            </strong>
        </div>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let m = messages();
    let frequency_creation = expect_context::<FrequencyCreationContext>();
    let on_create_frequency = move |_| {
        frequency_creation.trigger();
    };

    view! {
        <Title text=format!("{} | BeamRS", m.home)/>
        <section class="welcome-panel">
            <div class="eyebrow">{m.rust_powered}</div>
            <h1>{m.welcome}<span>"BeamRS"</span></h1>
            <p>{m.welcome_intro}</p>
            <div class="welcome-actions">
                <button
                    type="button"
                    class="primary-button"
                    aria-controls="frequency-creation-form"
                    on:click=on_create_frequency
                >
                    {m.create_frequency}
                </button>
                <A href="/settings" attr:class="text-link">{m.tune_identity}</A>
            </div>
        </section>
        <section class="explainer-grid" aria-label=m.how_it_works>
            <article><strong>"01"</strong><h2>{m.tune_in}</h2><p>{m.tune_in_info}</p></article>
            <article><strong>"02"</strong><h2>{m.send_ray}</h2><p>{m.send_ray_info}</p></article>
            <article><strong>"03"</strong><h2>{m.prism_it}</h2><p>{m.prism_info}</p></article>
        </section>
    }
}

#[component]
fn FrequencyPage() -> impl IntoView {
    let m = messages();
    let params = use_params_map();
    let frequency_id = move || {
        params.with(|params| {
            params
                .get("frequency_id")
                .and_then(|value| value.parse::<i32>().ok())
        })
    };
    let page = LocalResource::new(move || {
        let frequency_id = frequency_id();
        async move {
            let frequency_id = frequency_id.ok_or_else(|| m.bad_frequency_id.to_string())?;
            let frequencies = client::list_frequencies().await?;
            let frequency = frequencies
                .into_iter()
                .find(|frequency| frequency.id == frequency_id)
                .ok_or_else(|| {
                    m.missing_frequency
                        .replace("{id}", &frequency_id.to_string())
                })?;
            let feed = client::list_frequency_rays(frequency_id, None).await?;
            Ok::<_, String>((frequency, feed))
        }
    });

    view! {
        {move || match page.get() {
            None => view! { <PageLoading message=m.loading_frequency/> }.into_any(),
            Some(Err(error)) => view! { <PageError message=error/> }.into_any(),
            Some(Ok((frequency, feed))) => {
                view! {
                    <Title text=format!("#{} | BeamRS", frequency.name)/>
                    <section class="page-heading frequency-heading">
                        <div>
                            <span class="eyebrow">{m.frequency_number.replace("{id}", &frequency.id.to_string())}</span>
                            <h1>"#"{frequency.name.clone()}</h1>
                        </div>
                        <p>{m.frequency_intro}</p>
                    </section>
                    <RayComposer frequency=frequency.clone() on_created=move |_| page.refetch()/>
                    <section class="feed-section">
                        <PagedRayList
                            title=m.latest
                            feed=FeedKind::Frequency(frequency.id)
                            initial=feed
                            empty_message=m.quiet
                        />
                    </section>
                }
                .into_any()
            }
        }}
    }
}

#[component]
fn RayComposer(frequency: Frequency, on_created: impl Fn(Ray) + Clone + 'static) -> impl IntoView {
    let m = messages();
    let identity = expect_context::<RwSignal<IdentityState>>();
    let text = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let status = RwSignal::new(None::<(String, bool)>);
    let frequency_id = frequency.id;
    let frequency_name = frequency.name;

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let user = match identity.get_untracked() {
            IdentityState::Ready(user) => user,
            IdentityState::Loading => {
                status.set(Some((m.identity_pending.to_string(), true)));
                return;
            }
            IdentityState::Error(error) => {
                status.set(Some((format!("{}: {error}", m.identity_unavailable), true)));
                return;
            }
        };
        pending.set(true);
        status.set(Some((m.transmitting.to_string(), false)));
        let ray_text = text.get_untracked();
        let on_created = on_created.clone();
        spawn_local(async move {
            match client::create_ray(frequency_id, user.id, ray_text).await {
                Ok(ray) => {
                    text.set(String::new());
                    status.set(None);
                    on_created(ray);
                }
                Err(error) => status.set(Some((error, true))),
            }
            pending.set(false);
        });
    };

    view! {
        <section class="composer-panel">
            <form on:submit=submit>
                <label for="ray-text">{m.send_to.replace("{name}", &frequency_name)}</label>
                <textarea
                    id="ray-text"
                    name="text"
                    maxlength=MAX_RAY_TEXT_LEN
                    rows="3"
                    placeholder=m.ray_hint
                    required
                    prop:value=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                ></textarea>
                <div class="composer-footer">
                    <span>{move || text.get().chars().count()}"/"{MAX_RAY_TEXT_LEN}</span>
                    <button class="primary-button" type="submit" disabled=move || pending.get()>
                        {m.transmit}
                    </button>
                </div>
                <FormStatus status/>
            </form>
        </section>
    }
}

#[component]
fn UserPage() -> impl IntoView {
    let m = messages();
    let params = use_params_map();
    let username = move || params.with(|params| params.get("username"));
    let page = LocalResource::new(move || {
        let username = username();
        async move {
            let username = username.ok_or_else(|| m.missing_username.to_string())?;
            let authored = client::list_authored_rays(&username, None).await?;
            let prismed = client::list_prismed_rays(&username, None).await?;
            Ok::<_, String>((username, authored, prismed))
        }
    });

    view! {
        {move || match page.get() {
            None => view! { <PageLoading message=m.loading_profile/> }.into_any(),
            Some(Err(error)) => view! { <PageError message=error/> }.into_any(),
            Some(Ok((username, authored, prismed))) => {
                let initial = username.chars().next().unwrap_or('?');
                view! {
                    <Title text=format!("@{username} | BeamRS")/>
                    <section class="profile-header">
                        <div class="avatar" aria-hidden="true">{initial}</div>
                        <div>
                            <span class="eyebrow">{m.beam_profile}</span>
                            <h1>"@"{username.clone()}</h1>
                            <p>{m.profile_intro}</p>
                        </div>
                    </section>
                    <section class="feed-section">
                        <PagedRayList
                            title=m.authored
                            feed=FeedKind::Authored(username.clone())
                            initial=authored
                            empty_message=m.no_authored
                        />
                    </section>
                    <section class="feed-section">
                        <PagedRayList
                            title=m.prismed
                            feed=FeedKind::Prismed(username.clone())
                            initial=prismed
                            empty_message=m.no_prismed
                        />
                    </section>
                }
                .into_any()
            }
        }}
    }
}

#[component]
fn SettingsPage() -> impl IntoView {
    let locale = expect_context::<Locale>();
    let m = locale.messages();
    let identity = expect_context::<RwSignal<IdentityState>>();
    let username = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let status = RwSignal::new(None::<(String, bool)>);
    let toast = expect_context::<ToastContext>();

    Effect::new(move |_| {
        if let IdentityState::Ready(user) = identity.get() {
            username.set(user.username);
        }
    });

    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if pending.get_untracked() {
            return;
        }
        let user = match identity.get_untracked() {
            IdentityState::Ready(user) => user,
            IdentityState::Loading => {
                status.set(Some((m.identity_pending.to_string(), true)));
                return;
            }
            IdentityState::Error(error) => {
                status.set(Some((format!("{}: {error}", m.identity_unavailable), true)));
                return;
            }
        };
        pending.set(true);
        status.set(Some((m.retuning.to_string(), false)));
        let requested_username = username.get_untracked();
        spawn_local(async move {
            match client::update_username(user.id, requested_username).await {
                Ok(updated) => match client::store_identity(&updated) {
                    Ok(()) => {
                        username.set(updated.username.clone());
                        identity.set(IdentityState::Ready(updated.clone()));
                        status.set(Some((m.identity_updated.to_string(), false)));
                        toast.show(
                            m.now_transmitting.replace("{name}", &updated.username),
                            false,
                        );
                    }
                    Err(error) => status.set(Some((error, true))),
                },
                Err(error) => status.set(Some((error, true))),
            }
            pending.set(false);
        });
    };

    view! {
        <Title text=format!("{} | BeamRS", m.settings)/>
        <section class="page-heading">
            <div><span class="eyebrow">{m.controls}</span><h1>{m.settings}</h1></div>
            <p>{m.settings_intro}</p>
        </section>
        <div class="settings-grid">
            <section class="panel">
                <h2>{m.display_name}</h2>
                <p>{m.username_help}</p>
                <form class="stacked-form" on:submit=submit>
                    <label for="username-input">{m.username}</label>
                    <input
                        id="username-input"
                        name="username"
                        maxlength="40"
                        autocomplete="nickname"
                        required
                        prop:value=move || username.get()
                        on:input=move |event| username.set(event_target_value(&event))
                    />
                    <button class="primary-button" type="submit" disabled=move || pending.get()>
                        {m.update_identity}
                    </button>
                    <FormStatus status/>
                </form>
            </section>
            <BeamCanvas/>
            <section class="panel">
                <form method="post" action="/settings/language" class="stacked-form">
                    <label for="display-language">{m.language}</label>
                    <select id="display-language" name="lang">
                        {Locale::SUPPORTED.into_iter().map(|option| {
                                let selected = option == locale;
                                view! { <option value=option.code() lang=option.code() selected=selected>{option.native_name()}</option> }
                            }).collect_view()}
                    </select>
                    <button class="secondary-button" type="submit">{m.save_language}</button>
                </form>
            </section>
        </div>
    }
}

#[component]
fn BeamCanvas() -> impl IntoView {
    let m = messages();
    let canvas = NodeRef::<html::Canvas>::new();
    let _canvas_for_view = canvas;
    let passes = RwSignal::new(0_u32);

    #[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
    Effect::new(move |_| start_beam_animation(canvas, passes));

    view! {
        <section class="panel beam-lab">
            <div>
                <span class="eyebrow">{m.optics_lab}</span>
                <h2>{m.pass_counter}</h2>
                <p>{m.canvas_info}</p>
            </div>
            <canvas
                node_ref=_canvas_for_view
                width="640"
                height="220"
                aria-label=m.canvas_label
            ></canvas>
            <div class="counter">
                <strong>{move || passes.get()}</strong>
                <span>{m.passes}</span>
            </div>
        </section>
    }
}

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
fn start_beam_animation(canvas: NodeRef<html::Canvas>, passes: RwSignal<u32>) {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use send_wrapper::SendWrapper;
    use wasm_bindgen::{closure::Closure, JsCast};
    use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

    let Some(canvas) = canvas.get() else {
        return;
    };
    let canvas: HtmlCanvasElement = (*canvas).clone().unchecked_into();
    let Ok(Some(context)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(context) = context.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };
    let Some(window) = web_sys::window() else {
        return;
    };
    let reduce_motion = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    let duration = if reduce_motion { 8000.0 } else { 2600.0 };
    let started_at = Rc::new(Cell::new(None::<f64>));
    let frame_id = Rc::new(Cell::new(None::<i32>));
    let animation = Rc::new(RefCell::new(None::<Closure<dyn FnMut(f64)>>));
    let animation_ref = animation.clone();
    let animation_weak = Rc::downgrade(&animation);
    let window_ref = window.clone();
    let frame_id_ref = frame_id.clone();
    let cleanup_frame_id = SendWrapper::new(frame_id.clone());
    let cleanup_animation_ref = SendWrapper::new(animation_ref.clone());
    let cleanup_window = SendWrapper::new(window.clone());

    *animation_ref.borrow_mut() = Some(Closure::wrap(Box::new(move |now: f64| {
        let start = started_at.get().unwrap_or_else(|| {
            started_at.set(Some(now));
            now
        });
        let elapsed = now - start;
        if elapsed >= duration {
            let completed = (elapsed / duration).floor() as u32;
            passes.update(|passes| *passes += completed);
            started_at.set(Some(start + f64::from(completed) * duration));
        }

        let progress = ((now - started_at.get().unwrap_or(now)) / duration).clamp(0.0, 1.0);
        let width = f64::from(canvas.width());
        let height = f64::from(canvas.height());
        let x = -36.0 + progress * (width + 72.0);
        context.clear_rect(0.0, 0.0, width, height);
        context.set_fill_style_str("#10141d");
        context.fill_rect(0.0, 0.0, width, height);
        context.set_stroke_style_str("#303849");
        context.set_line_width(2.0);
        context.begin_path();
        context.move_to(30.0, height / 2.0);
        context.line_to(width - 30.0, height / 2.0);
        context.stroke();
        if let Ok(glow) =
            context.create_radial_gradient(x, height / 2.0, 2.0, x, height / 2.0, 55.0)
        {
            let _ = glow.add_color_stop(0.0, "rgba(255, 70, 86, 1)");
            let _ = glow.add_color_stop(0.25, "rgba(255, 38, 65, .7)");
            let _ = glow.add_color_stop(1.0, "rgba(255, 38, 65, 0)");
            context.set_fill_style_canvas_gradient(&glow);
            context.fill_rect(x - 60.0, height / 2.0 - 60.0, 120.0, 120.0);
        }
        context.set_fill_style_str("#ff304f");
        context.fill_rect(x - 13.0, height / 2.0 - 18.0, 26.0, 36.0);

        if let Some(animation) = animation_weak.upgrade() {
            if let Some(callback) = animation.borrow().as_ref() {
                if let Ok(id) =
                    window_ref.request_animation_frame(callback.as_ref().unchecked_ref())
                {
                    frame_id_ref.set(Some(id));
                }
            }
        }
    }) as Box<dyn FnMut(f64)>));

    if let Some(callback) = animation_ref.borrow().as_ref() {
        if let Ok(id) = window.request_animation_frame(callback.as_ref().unchecked_ref()) {
            frame_id.set(Some(id));
        }
    }
    on_cleanup(move || {
        if let Some(id) = cleanup_frame_id.get() {
            let _ = cleanup_window.cancel_animation_frame(id);
        }
        cleanup_animation_ref.borrow_mut().take();
    });
}

#[component]
fn PagedRayList(
    title: &'static str,
    feed: FeedKind,
    initial: FeedPage,
    empty_message: &'static str,
) -> impl IntoView {
    let m = messages();
    let rays = RwSignal::new(initial.rays);
    let cursor = RwSignal::new(initial.next_cursor);
    let loading = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let load_more = move |_| {
        if loading.get_untracked() {
            return;
        }
        let Some(next_cursor) = cursor.get_untracked() else {
            return;
        };
        loading.set(true);
        error.set(None);
        let feed = feed.clone();
        spawn_local(async move {
            match fetch_feed_page(feed, Some(next_cursor)).await {
                Ok(page) => {
                    rays.update(|current| current.extend(page.rays));
                    cursor.set(page.next_cursor);
                }
                Err(message) => error.set(Some(message)),
            }
            loading.set(false);
        });
    };
    view! {
        <div class="section-title">
            <h2>{title}</h2>
            <span>{move || rays.with(|current| current.len())}</span>
        </div>
        <RayList rays empty_message/>
        {move || {
            if cursor.get().is_some() {
                view! {
                    <div class="feed-pagination">
                        <button
                            class="secondary-button"
                            type="button"
                            disabled=move || loading.get()
                            on:click=load_more.clone()
                        >
                            {move || if loading.get() { m.loading } else { m.load_more }}
                        </button>
                    </div>
                }
                .into_any()
            } else {
                ().into_view().into_any()
            }
        }}
        {move || {
            error.get().map(|message| {
                view! {
                    <p class="form-status error" role="alert">{message}</p>
                }
                .into_any()
            })
        }}
    }
}

#[component]
fn RayList(rays: RwSignal<Vec<Ray>>, empty_message: &'static str) -> impl IntoView {
    view! {
        {move || {
            let current = rays.get();
            if current.is_empty() {
                view! {
                    <div class="empty-state">
                        <span aria-hidden="true">"◌"</span>
                        <p>{empty_message}</p>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <div class="ray-list">
                        <For
                            each=move || current.clone()
                            key=|ray| ray.id
                            children=move |ray| view! { <RayCard ray/> }
                        />
                    </div>
                }
                .into_any()
            }
        }}
    }
}

#[component]
fn RayCard(ray: Ray) -> impl IntoView {
    let locale = expect_context::<Locale>();
    let m = locale.messages();
    let identity = expect_context::<RwSignal<IdentityState>>();
    let toast = expect_context::<ToastContext>();
    let count = RwSignal::new(ray.prism_count);
    let prismed = RwSignal::new(false);
    let pending = RwSignal::new(false);
    let users_prismed = ray.users_prismed.clone();
    let ray_id = ray.id;

    Effect::new(move |_| {
        if let IdentityState::Ready(user) = identity.get() {
            prismed.set(
                users_prismed
                    .iter()
                    .any(|username| username == &user.username),
            );
        }
    });

    let toggle = move |_| {
        if pending.get_untracked() {
            return;
        }
        let user = match identity.get_untracked() {
            IdentityState::Ready(user) => user,
            IdentityState::Loading => {
                toast.show(m.identity_pending, true);
                return;
            }
            IdentityState::Error(error) => {
                toast.show(format!("{}: {error}", m.identity_unavailable), true);
                return;
            }
        };
        let target = !prismed.get_untracked();
        pending.set(true);
        spawn_local(async move {
            match client::set_prism(user.id, ray_id, target).await {
                Ok(result) => {
                    count.set(result.prism_count);
                    prismed.set(result.prismed);
                }
                Err(error) => toast.show(error, true),
            }
            pending.set(false);
        });
    };
    let author = ray.user_name;

    view! {
        <article class="ray-card">
            <div class="ray-accent" aria-hidden="true"></div>
            <div class="ray-body">
                <div class="ray-meta">
                    {if author.is_empty() {
                        view! { <span>{m.unknown}</span> }.into_any()
                    } else {
                        view! { <A href=format!("/user/{author}")>"@"{author}</A> }.into_any()
                    }}
                    <span>{m.ray_number.replace("{id}", &ray.id.to_string())}</span>
                </div>
                <p>{ray.text}</p>
                <button
                    class="prism-button"
                    class:active=move || prismed.get()
                    type="button"
                    aria-pressed=move || prismed.get().to_string()
                    disabled=move || pending.get()
                    on:click=toggle
                >
                    <span class="prism-icon" aria-hidden="true">
                        {move || if prismed.get() { "◆" } else { "◇" }}
                    </span>
                    <span class="prism-count">
                        {move || locale.prism_count(count.get())}
                    </span>
                </button>
            </div>
        </article>
    }
}

#[component]
fn FormStatus(status: RwSignal<Option<(String, bool)>>) -> impl IntoView {
    view! {
        <p
            class="form-status"
            class:error=move || status.get().is_some_and(|(_, is_error)| is_error)
            role="status"
        >
            {move || status.get().map(|(message, _)| message).unwrap_or_default()}
        </p>
    }
}

#[component]
fn Toast() -> impl IntoView {
    let toast = expect_context::<ToastContext>();
    view! {
        <div
            class="toast"
            class:visible=move || toast.state.get().is_some()
            class:error=move || toast.state.get().is_some_and(|(_, is_error)| is_error)
            role="status"
            aria-live="polite"
        >
            {move || toast.state.get().map(|(message, _)| message).unwrap_or_default()}
        </div>
    }
}

#[component]
fn PageLoading(message: &'static str) -> impl IntoView {
    view! { <div class="page-state" role="status">{message}</div> }
}

#[component]
fn PageError(message: String) -> impl IntoView {
    let m = messages();
    view! {
        <div class="page-state error" role="alert">
            <h1>{m.signal_lost}</h1>
            <p>{message}</p>
            <A href="/" attr:class="primary-button">{m.return_home}</A>
        </div>
    }
}

#[component]
fn NotFoundPage() -> impl IntoView {
    let m = messages();
    view! {
        <Title text=format!("{} | BeamRS", m.not_found)/>
        <div class="page-state error">
            <h1>{m.frequency_not_found}</h1>
            <p>{m.route_unknown}</p>
            <A href="/" attr:class="primary-button">{m.return_home}</A>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_state_tracks_ready_user() {
        let state = IdentityState::Ready(User {
            id: 7,
            username: "beam_user".to_string(),
        });
        assert!(matches!(state, IdentityState::Ready(user) if user.id == 7));
    }
}
