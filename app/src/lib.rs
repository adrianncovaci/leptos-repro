use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/repro-crash.css" />

        <Title text="Welcome to Leptos" />

        <Router>
            <main>
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=StaticSegment("") view=NestedClosureBug />
                </Routes>
            </main>
        </Router>
    }
}

#[server]
async fn get_fast_data() -> Result<bool, ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    leptos::logging::log!("[SERVER] fast_data resolved: true");
    Ok(true)
}

#[server]
async fn get_slow_data() -> Result<Vec<String>, ServerFnError> {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let data = vec![
        "File 1".to_string(),
        "File 2".to_string(),
        "File 3".to_string(),
        "File 4".to_string(),
    ];
    leptos::logging::log!("[SERVER] slow_data resolved: {} items", data.len());
    Ok(data)
}

#[component]
pub fn NestedClosureBug() -> impl IntoView {
    let fast_resource = Resource::new(
        || (),
        |_| async {
            leptos::logging::log!("[CLIENT] fast_resource: fetcher START");
            let result = get_fast_data().await;
            leptos::logging::log!("[CLIENT] fast_resource: fetcher COMPLETE {:?}", result);
            result
        },
    );

    let slow_resource = Resource::new(
        || (),
        |_| async {
            leptos::logging::log!("[CLIENT] slow_resource: fetcher START");
            let result = get_slow_data().await;
            leptos::logging::log!(
                "[CLIENT] slow_resource: fetcher COMPLETE {:?}",
                result.as_ref().map(|v| v.len())
            );
            result
        },
    );

    view! {
        <div style="max-width: 800px; margin: 20px auto; font-family: sans-serif;">
            <h1>"🐛 Nested Closure Hydration Bug"</h1>

            <div style="background: #ffe0e0; border: 2px solid #ff0000; padding: 20px; margin: 20px 0;">
                <h2>"❌ This WILL cause hydration errors (sometimes)"</h2>
                <p>
                    <strong>"Reload the page multiple times to trigger the race condition."</strong>
                </p>
            </div>

            <div style="background: #f0f0f0; padding: 20px; margin: 20px 0;">
                <h3>"The Bug:"</h3>
                <p>"We have two resources with different loading times:"</p>
                <ul>
                    <li>
                        <code>"fast_resource"</code>
                        " - resolves in 10ms"
                    </li>
                    <li>
                        <code>"slow_resource"</code>
                        " - resolves in 100ms"
                    </li>
                </ul>
                <p>
                    "The Transition only tracks "<code>"fast_resource"</code>
                    " in its outer closure."
                </p>
                <p>
                    "The "<code>"slow_resource"</code>" is accessed in a nested "
                    <code>"{move || ...}"</code>" closure."
                </p>
            </div>

            <h2>"The Broken Code:"</h2>

            <Transition fallback=move || {
                view! { <p>"Loading..."</p> }
            }>
                {move || {
                    leptos::logging::log!("[VIEW OUTER] fast_resource={:?}", fast_resource.get());
                    match fast_resource.get() {
                        None => {
                            leptos::logging::log!("[VIEW OUTER] Rendering fallback");
                            view! { <div></div> }.into_any()
                        }
                        Some(Ok(can_show)) => {
                            leptos::logging::log!(
                                "[VIEW OUTER] Rendering content (can_show={})", can_show
                            );
                            view! {
                                <div style="border: 3px solid blue; padding: 20px; margin: 20px 0;">
                                    <h3>"Content Area (fast_resource loaded)"</h3>
                                    <p>"fast_resource value: " {can_show.to_string()}</p>

                                    <div style="border: 2px solid orange; padding: 15px; margin-top: 15px;">
                                        <h4>"File List (from slow_resource):"</h4>
                                        {move || {
                                            let slow_val = slow_resource.get();
                                            leptos::logging::log!(
                                                "[VIEW NESTED] slow_resource={:?}", slow_val.as_ref().map(|r| r.as_ref().map(|v| v.len()))
                                            );
                                            match slow_val {
                                                None => {
                                                    leptos::logging::log!(
                                                        "[VIEW NESTED] Rendering 'Still loading...'"
                                                    );

                                                    view! { <p>"Still loading files..."</p> }
                                                        .into_any()
                                                }
                                                Some(Ok(files)) => {
                                                    if files.is_empty() {
                                                        leptos::logging::log!(
                                                            "[VIEW NESTED] Rendering 'No files found'"
                                                        );
                                                        view! { <p>"No files found."</p> }.into_any()
                                                    } else {
                                                        leptos::logging::log!(
                                                            "[VIEW NESTED] Rendering {} files", files.len()
                                                        );
                                                        view! {
                                                            <ul>
                                                                {files
                                                                    .iter()
                                                                    .map(|file| {
                                                                        let file = file.clone();
                                                                        view! { <li>{file}</li> }
                                                                    })
                                                                    .collect_view()}
                                                            </ul>
                                                        }
                                                            .into_any()
                                                    }
                                                }
                                                Some(Err(_)) => {
                                                    view! { <p>"Error loading files"</p> }.into_any()
                                                }
                                            }
                                        }}
                                    </div>
                                </div>
                            }
                                .into_any()
                        }
                        Some(Err(_)) => view! { <p>"Error"</p> }.into_any(),
                    }
                }}
            </Transition>

            <div style="background: #d4edda; border: 2px solid #28a745; padding: 20px; margin: 20px 0;">
                <h3>"✅ The Fix:"</h3>
                <p>"Access BOTH resources in the same outer closure:"</p>
                <pre style="background: #f8f9fa; padding: 10px; overflow-x: auto;">
                    {"<Transition>
                    {move || {
                       match (fast_resource.get(), slow_resource.get()) {
                           (Some(Ok(can_show)), Some(Ok(files))) => {
                               // Both loaded, render without nested closure
                               view! { ... }
                           }
                           _ => view! { <div></div> }
                       }
                    }}
                    </Transition>"}
                </pre>
                <p>"Now Transition waits for BOTH resources before rendering."</p>
            </div>
        </div>
    }
}
