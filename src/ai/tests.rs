use crate::{Root, Workspace};
use gpui::{px, size, AppContext, TestAppContext};

#[gpui::test]
fn assistant_reuses_preview_and_restores_layout(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    cx.update(crate::bind_workspace_keys);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| {
            let mut app = Workspace::with_markdown(w, cx);
            app.settings.ai.enabled = true;
            app
        });
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    cx.simulate_resize(size(px(940.), px(580.)));
    cx.run_until_parked();
    let editor = cx.debug_bounds("source-pane").unwrap();
    let paper = cx.debug_bounds("paper-scroll").unwrap();
    let shortcut = if cfg!(target_os = "macos") {
        "cmd-shift-i"
    } else {
        "ctrl-shift-i"
    };
    cx.simulate_keystrokes(shortcut);
    cx.run_until_parked();
    let panel = cx
        .debug_bounds("ai-panel")
        .expect("AI panel should open alongside the editor");
    assert!(editor.right() <= panel.left() && panel.right() <= px(940.));
    assert_eq!(cx.debug_bounds("source-pane").unwrap(), editor);
    // GPUI keeps the previous bounds for absent elements. Resize to distinguish a
    // stale rectangle from a preview which was laid out behind the assistant.
    cx.simulate_resize(size(px(1140.), px(580.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("ai-panel").unwrap().right() > px(1100.));
    assert!(cx
        .debug_bounds("paper-scroll")
        .is_none_or(|p| p.right() <= px(940.)));
    cx.simulate_keystrokes(shortcut);
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!view.read(cx).assistant.open));
    assert!(cx.debug_bounds("paper-scroll").unwrap().right() > px(1100.));
    cx.simulate_resize(size(px(940.), px(580.)));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("paper-scroll").unwrap(), paper);
}

use super::{review::Review, Action};
use crate::{Command, Format};

#[gpui::test]
fn decisions_belong_to_the_source_tab_and_are_undoable(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("稿件.md");
    std::fs::write(&path, "磁盘内容").unwrap();
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    let source = "未保存\n第一段\n正文\n第二段\n后文";
    cx.simulate_resize(size(px(940.), px(580.)));
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.settings.ai.enabled = true;
            app.open(path.clone(), w, cx).unwrap();
            app.editor
                .update(cx, |e, cx| e.replace_document(source, w, cx));
            app.handle(Command::Ai(Action::Toggle), w, cx);
            let id = app.id;
            app.load(None, Format::Markdown, "其他标签".into(), w, cx);
            app.finish_ai(
                id,
                Ok(Review::new(
                    source.into(),
                    0..source.len(),
                    "未保存\n改甲\n正文\n改乙\n后文",
                )),
            );
            assert!(app.assistant.review.is_none());
            assert_eq!(app.editor.read(cx).value().as_str(), "其他标签");
            app.select_doc(id, w, cx);
            assert_eq!(app.editor.read(cx).value().as_str(), source);
        })
    });
    cx.run_until_parked();
    let reject = cx.debug_bounds("ai-reject").unwrap();
    cx.simulate_click(reject.center(), Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let app = view.read(cx);
        assert_eq!(app.assistant.review.as_ref().unwrap().remaining(), 1);
        assert_eq!(app.editor.read(cx).value().as_str(), source);
        assert!(!app.review);
    });
    let accept = cx.debug_bounds("ai-accept").unwrap();
    cx.simulate_click(accept.center(), Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let app = view.read(cx);
        assert_eq!(app.editor.read(cx).value().as_str(), source);
        assert!(!app.review);
        assert!(app.assistant.page == super::Page::Final);
        assert_eq!(
            app.assistant.review.as_ref().unwrap().preview(),
            "未保存\n第一段\n正文\n改乙\n后文"
        );
    });
    for id in ["ai-undo", "ai-accept", "ai-apply"] {
        let target = cx.debug_bounds(id).unwrap().center();
        cx.simulate_click(target, Default::default());
        cx.run_until_parked();
    }
    cx.update(|_, cx| {
        let app = view.read(cx);
        assert_eq!(
            app.editor.read(cx).value().as_str(),
            "未保存\n第一段\n正文\n改乙\n后文"
        );
        assert!(app.review && app.dirty(cx));
        assert!(app.assistant.review.is_none());
    });
    assert_eq!(std::fs::read_to_string(path).unwrap(), "磁盘内容");
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-z"
    } else {
        "ctrl-z"
    });
    cx.update(|_, cx| assert_eq!(view.read(cx).editor.read(cx).value().as_str(), source));
}

#[gpui::test]
fn stale_proposals_cannot_overwrite_typing(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.settings.ai.enabled = true;
            app.load(None, Format::Markdown, "旧稿".into(), w, cx);
            app.editor
                .update(cx, |e, cx| e.replace_document("刚输入的内容", w, cx));
            app.finish_ai(
                app.id,
                Ok(Review::new("旧稿".into(), 0.."旧稿".len(), "AI 改稿")),
            );
            app.handle(Command::Ai(Action::AcceptAll), w, cx);
            app.handle(Command::Ai(Action::ApplyReview), w, cx);
            assert_eq!(app.assistant.notice, Some(super::CHANGED));
            assert_eq!(app.editor.read(cx).value().as_str(), "刚输入的内容");
            assert!(!app.review);
            app.handle(Command::Ai(Action::DiscardReview), w, cx);
            assert!(app.assistant.review.is_none());
            assert_eq!(app.editor.read(cx).value().as_str(), "刚输入的内容");
        })
    });
}

#[gpui::test]
fn endpoint_changes_never_reuse_typed_keys(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.settings.ai.enabled = true;
            app.handle(Command::Ai(Action::Configure), w, cx);
            app.handle(Command::Ai(Action::Preset(super::client::OPENAI)), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.ai_fields()
                .key
                .update(cx, |e, cx| e.set_value("fake-secret", w, cx));
            app.read_ai_settings(cx).unwrap();
            assert!(!serde_json::to_string(&app.draft)
                .unwrap()
                .contains("fake-secret"));
            app.settings.ai = app.draft.ai.clone();
            app.ai_fields()
                .url
                .update(cx, |e, cx| e.set_value("https://other.example/v1", w, cx));
        })
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert!(app.ai_fields().key.read(cx).value().is_empty());
            app.read_ai_settings(cx).unwrap();
            assert!(!app
                .draft
                .ai
                .current()
                .has_key_for(&app.draft.ai.current().base_url));
            app.settings.ai = app.draft.ai.clone();
            app.handle(Command::Ai(Action::Preset(super::client::OPENAI)), w, cx);
        });
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |app, cx| {
            app.read_ai_settings(cx).unwrap();
            assert!(
                app.draft
                    .ai
                    .current()
                    .has_key_for(&app.draft.ai.current().base_url),
                "switching back must allow using and removing that provider's key"
            );
        });
    });
}

#[gpui::test]
fn selection_action_keeps_panel_open_without_expanding_scope(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.settings.ai = Default::default();
            app.settings.ai.enabled = true;
            app.load(None, Format::Markdown, "不应上传全文".into(), w, cx);
            app.handle(Command::Ai(Action::Open), w, cx);
            assert!(!app.assistant.prompt.read(cx).value().is_empty());
            app.settings.ai.profiles[0].model = "demo".into();
            app.handle(Command::Ai(Action::Open), w, cx);
            assert!(app.assistant.open);
            assert!(app.request_ai(true, cx).is_err());
            assert!(app.assistant.pending.is_none());
        })
    });
}

#[gpui::test]
fn local_request_reviews_only_the_selection_and_keeps_the_original_tab(cx: &mut TestAppContext) {
    use std::time::{Duration, Instant};
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    let (config, service) = model_server();
    let source = "未选择的引言🌟原文未选择的结论";
    let start = "未选择的引言🌟".len();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.settings.ai = config;
            app.load(None, Format::Markdown, source.into(), w, cx);
            app.editor.update(cx, |e, cx| {
                e.select_bytes(start..start + "原文".len(), w, cx);
            });
            app.handle(Command::Ai(Action::Open), w, cx);
        })
    });
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("润色").unwrap().right(),
        cx.debug_bounds("校对").unwrap().left()
    );
    let send = cx.debug_bounds("ai-send").unwrap();
    cx.simulate_click(send.center(), Default::default());
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert!(
                app.assistant.pending.is_some() || app.assistant.review.is_some(),
                "{:?}",
                app.assistant.notice
            );
            app.load(None, Format::Markdown, "保持不变".into(), w, cx);
            assert_eq!(
                app.others.len(),
                1,
                "switching tabs must retain an active review in the initial tab"
            );
        })
    });
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        cx.run_until_parked();
        if cx.update(|_, cx| view.read(cx).others[0].assistant.pending.is_none()) {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(10));
    }
    let (_, body) = service.join().unwrap();
    assert_eq!(body["messages"][1]["content"], "原文");
    assert!(!body.to_string().contains("未选择"));
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert_eq!(app.editor.read(cx).value().as_str(), "保持不变");
            app.select_doc(1, w, cx);
            let review = app.assistant.review.as_ref().unwrap();
            assert_eq!(review.original, source);
            assert_eq!(review.proposed, "未选择的引言🌟修订稿未选择的结论");
            assert!(!app.dirty(cx));
        })
    });
    cx.run_until_parked();
    for (target, page) in [
        ("ai-page-3", super::Page::Columns),
        ("ai-page-4", super::Page::Final),
        ("ai-page-1", super::Page::Original),
        ("ai-page-2", super::Page::Proposed),
        ("ai-page-0", super::Page::Changes),
    ] {
        let bounds = cx.debug_bounds(target).unwrap();
        cx.simulate_click(bounds.center(), Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| assert!(view.read(cx).assistant.page == page));
    }
}

pub(super) fn model_server() -> (
    super::Config,
    std::thread::JoinHandle<(String, serde_json::Value)>,
) {
    use super::Config;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        time::Duration,
    };
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let config = Config {
        enabled: true,
        profiles: vec![super::profiles::Profile {
            base_url: format!("http://{}/v1", server.local_addr().unwrap()),
            model: "local-model".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let serve = std::thread::spawn(move || {
        let (mut conn, _) = server.accept().unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut reader = BufReader::new(&conn);
        let mut headers = String::new();
        loop {
            let mut line = String::new();
            assert_ne!(reader.read_line(&mut line).unwrap(), 0);
            if line == "\r\n" {
                break;
            }
            headers.push_str(&line);
        }
        assert!(headers.starts_with("POST /v1/chat/completions HTTP/1.1"));
        let size = headers
            .lines()
            .find_map(|s| s.strip_prefix("content-length: "))
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let mut body = vec![0; size];
        reader.read_exact(&mut body).unwrap();
        let raw = r#"{"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":"修订稿"}}]}"#;
        write!(
            conn,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            raw.len(),
            raw
        )
        .unwrap();
        (
            headers,
            serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        )
    });
    (config, serve)
}

fn catalog_server(
    replies: Vec<(u16, &'static str)>,
) -> (String, std::thread::JoinHandle<Vec<String>>) {
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        time::Duration,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/custom/v1/", listener.local_addr().unwrap());
    let handle = std::thread::spawn(move || {
        replies.into_iter().map(|(code, payload)| {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut reader = BufReader::new(&stream);
            let mut headers = String::new();
            loop {
                let mut line = String::new();
                assert_ne!(reader.read_line(&mut line).unwrap(), 0);
                if line == "\r\n" { break; }
                headers.push_str(&line);
            }
            write!(stream, "HTTP/1.1 {code} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}", payload.len()).unwrap();
            headers
        }).collect()
    });
    (base, handle)
}

#[test]
fn paginated_model_requests_use_only_the_provider_and_key() {
    let (base, server) = catalog_server(vec![
        (
            200,
            r#"{"data":[{"id":"model-z"},{"id":"vendor/a"}],"has_more":true,"last_id":"vendor/a"}"#,
        ),
        (200, r#"{"data":[{"id":"model-b"},{"id":"vendor/a"}]}"#),
    ]);
    let models = futures_lite::future::block_on(async_compat::Compat::new(super::client::models(
        &base,
        Some("test-only-token"),
    )))
    .unwrap();
    assert_eq!(models, ["model-b", "model-z", "vendor/a"]);
    let requests = server.join().unwrap();
    assert!(requests[0].starts_with("GET /custom/v1/models HTTP/1.1"));
    assert!(requests[1].starts_with("GET /custom/v1/models?after=vendor%2Fa HTTP/1.1"));
    for req in requests {
        assert!(req.contains("authorization: Bearer test-only-token"));
        assert!(!req.contains("content-type: application/json"));
    }
}

#[test]
fn discovery_errors_do_not_leak_private_details() {
    let run = |base: &str| {
        futures_lite::future::block_on(async_compat::Compat::new(super::client::models(base, None)))
    };
    assert_eq!(
        run("https://api.example/v1"),
        Err(super::client::MISSING_KEY)
    );
    assert!(run("http://api.example/v1").is_err());
    for code in [200, 302, 401, 403, 404, 429, 500] {
        let (base, server) = catalog_server(vec![(code, r#"{"error":"private-response"}"#)]);
        let msg = run(&base).unwrap_err();
        assert!(!msg.contains("private-response"));
        if code == 401 || code == 403 {
            assert!(msg.contains("API Key"));
        }
        assert!(!server.join().unwrap()[0].contains("authorization:"));
    }
    let (base, server) = catalog_server(vec![(200, r#"{"data":[]}"#)]);
    assert!(run(&base).unwrap().is_empty());
    server.join().unwrap();
}

#[gpui::test]
fn ai_is_opt_in_even_for_existing_providers(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    cx.update(crate::bind_workspace_keys);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| {
            let mut app = Workspace::with_markdown(w, cx);
            app.settings.ai = serde_json::from_str(r#"{"base_url":"https://example.com/v1","model":"kept","keyed_urls":["https://example.com/v1/chat/completions"]}"#).unwrap();
            app
        });
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    assert!(!super::Config::default().enabled);
    assert!(cx.debug_bounds("icon-tabler/sparkles").is_none());
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-shift-i"
    } else {
        "ctrl-shift-i"
    });
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert!(!app.settings.ai.enabled && !app.assistant.open);
            assert!(app.request_ai(false, cx).is_err());
            app.handle(Command::Ai(Action::Configure), w, cx);
            app.handle(Command::Ai(Action::TestConnection), w, cx);
        })
    });
    cx.run_until_parked();
    cx.cx
        .background_executor
        .advance_clock(std::time::Duration::from_secs(2));
    cx.run_until_parked();
    assert!(cx.debug_bounds("ai-enable").is_some());
    assert!(cx.debug_bounds("ai-test").is_none());
    cx.update(|_, cx| {
        let app = view.read(cx);
        assert!(app.ai_form.catalog.result.is_none());
        assert!(app
            .settings
            .ai
            .current()
            .has_key_for(&app.settings.ai.current().base_url));
    });
}

#[gpui::test]
fn disabling_ai_cancels_pending_work_across_tabs(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.settings.ai.enabled = true;
            for text in ["first", "second"] {
                app.load(None, Format::Markdown, text.into(), w, cx);
                app.handle(Command::Ai(Action::Open), w, cx);
                assert!(app.assistant.open);
                app.assistant.pending = Some(super::Pending {
                    profile: app.settings.ai.current().clone(),
                    _task: cx.background_executor().spawn(std::future::pending()),
                });
            }
            assert_eq!(app.others.len(), 1);
            app.handle(Command::Ai(Action::Configure), w, cx);
            app.handle(Command::Ai(Action::Enable), w, cx);
            for doc in app.active.iter().chain(&app.others) {
                assert!(doc.assistant.pending.is_none());
            }
            assert!(app.read_ai_settings(cx).unwrap().is_empty());
            app.install_draft(w, cx);
            app.handle(Command::Preferences, w, cx);
            assert!(!app.preferences && !app.settings.ai.enabled);
            app.handle(Command::Ai(Action::Open), w, cx);
            app.finish_ai(app.id, Ok(Review::new("second".into(), 0..6, "late")));
            for doc in app.active.iter().chain(&app.others) {
                assert!(!doc.assistant.open && !doc.assistant.has_work());
            }
        })
    });
}

#[gpui::test]
fn automatic_and_manual_model_selection(cx: &mut TestAppContext) {
    use std::time::{Duration, Instant};
    let (base, server) = catalog_server(vec![
        (200, r#"{"data":[{"id":"local-a"},{"id":"local-b"}]}"#),
        (200, r#"{"data":[{"id":"authenticated"}]}"#),
        (200, r#"{"data":[{"id":"restored"}]}"#),
    ]);
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| {
            let mut app = Workspace::new(w, cx);
            app.settings.ai = super::Config {
                profiles: vec![super::profiles::Profile {
                    base_url: base,
                    model: "custom".into(),
                    ..Default::default()
                }],
                ..Default::default()
            };
            app
        });
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    let wait = |cx: &mut gpui::VisualTestContext| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            cx.run_until_parked();
            if let Some(result) = cx.update(|_, cx| view.read(cx).ai_form.catalog.result.clone()) {
                return result.unwrap();
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let click = |id: &'static str, cx: &mut gpui::VisualTestContext| {
        let button = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(button.center(), Default::default());
        cx.run_until_parked();
    };
    cx.simulate_resize(size(px(1100.), px(960.)));
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.handle(Command::Ai(Action::Configure), w, cx)
        })
    });
    cx.run_until_parked();
    click("ai-enable", cx);
    cx.cx
        .background_executor
        .advance_clock(Duration::from_millis(700));
    assert_eq!(wait(cx), ["local-a", "local-b"]);
    cx.update(|_, cx| {
        let app = view.read(cx);
        assert_eq!(app.ai_fields().model.read(cx).value().as_str(), "custom");
        assert!(!app.settings.ai.enabled);
    });
    click("ai-models", cx);
    cx.simulate_input("b");
    cx.run_until_parked();
    click("ai-model-1", cx);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert_eq!(app.ai_fields().model.read(cx).value().as_str(), "local-b");
            app.ai_fields()
                .key
                .update(cx, |e, cx| e.set_value("draft-key", w, cx));
        })
    });
    cx.run_until_parked();
    click("ai-test", cx);
    assert_eq!(wait(cx), ["authenticated"]);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.handle(Command::Ai(Action::AddProfile), w, cx);
            assert!(app.ai_form.catalog.result.is_none());
            assert!(app.ai_fields().model.read(cx).value().is_empty());
            app.handle(Command::Ai(Action::SelectProfile(0)), w, cx);
            assert!(app.ai_form.catalog.result.is_none());
            assert_eq!(app.ai_fields().model.read(cx).value().as_str(), "local-b");
        })
    });
    cx.run_until_parked();
    cx.cx
        .background_executor
        .advance_clock(Duration::from_millis(700));
    assert_eq!(wait(cx), ["restored"]);
    let headers = server.join().unwrap();
    assert!(headers[2].contains("authorization: Bearer draft-key"));
    assert!(!headers[0].contains("authorization:"));
    assert!(headers[1].contains("authorization: Bearer draft-key"));
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert_eq!(app.settings.ai.current().model, "custom");
            app.handle(Command::Ai(Action::Preset(super::OPENAI)), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let app = view.read(cx);
        assert!(app.ai_fields().key.read(cx).value().is_empty());
        assert!(app.ai_form.catalog.result.is_none());
    });
    click("ai-enable", cx);
    cx.cx
        .background_executor
        .advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |app, cx| {
            assert!(!app.ai_settings_visible());
            assert!(app.ai_form.catalog.result.is_none());
            assert!(app.read_ai_settings(cx).unwrap().is_empty());
            assert_eq!(app.draft.ai, app.settings.ai);
        })
    });
}

#[test]
fn legacy_profiles_retain_their_keychain_service_and_model() {
    let legacy = r#"{"enabled":true,"base_url":"https://example.org/v1","model":"old","keyed_urls":["https://example.org/v1/chat/completions"]}"#;
    let config: super::Config = serde_json::from_str(legacy).unwrap();
    assert!(config.enabled);
    let p = config.current();
    assert_eq!(p.model, "old");
    assert!(p.has_key_for(&p.base_url));
    let url = "https://example.org/v1/chat/completions";
    assert_eq!(p.service(url), format!("AuroraTex AI {url}"));
    let mut data = serde_json::to_value(&config).unwrap();
    assert_eq!(
        serde_json::from_value::<super::Config>(data.clone()).unwrap(),
        config
    );
    // Even a manually duplicated entry must not reuse an account.
    data["profiles"] = serde_json::json!([p, p]);
    data["active"] = serde_json::json!(100);
    let restored: super::Config = serde_json::from_value(data).unwrap();
    assert_ne!(restored.current().service(url), p.service(url));
    assert!(!restored.current().has_key_for(&p.base_url));
}

#[gpui::test]
fn profiles_share_an_endpoint_without_sharing_keys_or_models(cx: &mut TestAppContext) {
    use crate::settings::Settings;
    use std::time::{Duration, Instant};
    let (config, server) = model_server();
    let base = config.current().base_url.clone();
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| {
            let mut app = Workspace::new(w, cx);
            app.settings.ai = config;
            app.load(None, Format::Markdown, "原文".into(), w, cx);
            app
        });
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    let click = |id: &'static str, cx: &mut gpui::VisualTestContext| {
        let bounds = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        cx.simulate_click(bounds.center(), Default::default());
        cx.run_until_parked();
    };
    cx.simulate_resize(size(px(1060.), px(800.)));
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.handle(Command::Ai(Action::Configure), w, cx);
            let fields = app.ai_fields();
            fields.name.update(cx, |e, cx| e.set_value("账号 A", w, cx));
            fields
                .key
                .update(cx, |e, cx| e.set_value("secret-A", w, cx));
        });
    });
    cx.run_until_parked();
    click("ai-add", cx);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert_eq!(app.draft.ai.active, 1);
            let fields = app.ai_fields();
            assert!(fields.key.read(cx).value().is_empty());
            assert!(fields.model.read(cx).value().is_empty());
            fields.url.update(cx, |e, cx| e.set_value(base, w, cx));
        });
    });
    cx.run_until_parked();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            let fields = app.ai_fields();
            fields.name.update(cx, |e, cx| e.set_value("账号 B", w, cx));
            fields
                .model
                .update(cx, |e, cx| e.set_value("model-B", w, cx));
            fields
                .key
                .update(cx, |e, cx| e.set_value("secret-B", w, cx));
        });
    });
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("ai-profile-0").unwrap().right(),
        cx.debug_bounds("ai-profile-1").unwrap().left()
    );
    assert_eq!(
        cx.debug_bounds("Ollama").unwrap().right(),
        cx.debug_bounds("LM Studio").unwrap().left()
    );
    click("ai-profile-0", cx);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert_eq!(app.ai_fields().key.read(cx).value().as_str(), "secret-A");
            assert_eq!(app.settings.ai.profiles.len(), 1);
            app.handle(Command::ApplySettings, w, cx);
            assert!(app.ai_fields().key.read(cx).value().is_empty());
            let config = Settings::load().ai;
            assert_eq!(config, app.settings.ai);
            assert!(!serde_json::to_string(&config).unwrap().contains("secret-"));
            assert_eq!(config.profiles.len(), 2);
            assert_eq!(config.current().model, "local-model");
            for (p, key) in config.profiles.iter().zip(["secret-A", "secret-B"]) {
                let task = app.ai_form.credentials(p, cx).unwrap();
                assert_eq!(
                    futures_lite::future::block_on(task).unwrap().as_deref(),
                    Some(key)
                );
            }
            app.handle(Command::Preferences, w, cx);
            app.handle(Command::Ai(Action::Open), w, cx);
        });
    });
    cx.run_until_parked();
    click("ai-profile-1", cx);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert_eq!(Settings::load().ai.current().name, "账号 B");
            assert!(app.assistant.pending.is_none());
            app.handle(Command::Ai(Action::Request(false)), w, cx);
        });
    });
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        cx.run_until_parked();
        if cx.update(|_, cx| view.read(cx).assistant.pending.is_none()) {
            break;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(10));
    }
    let (headers, body) = server.join().unwrap();
    assert!(headers.contains("authorization: Bearer secret-B"));
    assert!(!headers.contains("secret-A"));
    assert_eq!(body["model"], "model-B");

    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.handle(Command::Ai(Action::Configure), w, cx);
        });
    });
    cx.run_until_parked();
    click("ai-delete", cx);
    click("ai-confirm-delete", cx);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert_eq!(app.draft.ai.profiles.len(), 1);
            assert_eq!(Settings::load().ai.profiles.len(), 2);
            let edits = app.read_ai_settings(cx).unwrap();
            let old = app.settings.ai.current();
            let endpoint = super::client::endpoint(&old.base_url).unwrap();
            assert!(matches!(&edits[..], [super::form::KeyEdit::Delete(id)] if id == &old.service(endpoint.as_str())));
            app.handle(Command::ApplySettings, w, cx);
            let saved = Settings::load().ai;
            assert_eq!(saved.profiles.len(), 1);
            assert_eq!(saved.current().name, "账号 A");
            let task = app.ai_form.credentials(saved.current(), cx).unwrap();
            assert_eq!(futures_lite::future::block_on(task).unwrap().as_deref(), Some("secret-A"));
        });
    });
}

#[gpui::test]
fn invalid_inactive_profile_blocks_apply_and_cancel_discards_edits(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            let initial = app.settings.ai.clone();
            app.handle(Command::Ai(Action::Configure), w, cx);
            app.handle(Command::Ai(Action::Enable), w, cx);
            app.handle(Command::Ai(Action::AddProfile), w, cx);
            app.ai_fields()
                .url
                .update(cx, |e, cx| e.set_value("http://bad.example", w, cx));
            app.handle(Command::Ai(Action::SelectProfile(0)), w, cx);
            app.handle(Command::ApplySettings, w, cx);
            assert_eq!(app.draft.ai.active, 1);
            assert_eq!(app.settings.ai, initial);
            app.handle(Command::Preferences, w, cx);
            assert!(app.ai_form.entries.is_empty());
            app.handle(Command::Ai(Action::Configure), w, cx);
            assert_eq!(app.draft.ai, initial);
            assert!(!app.ai_settings_visible());
        });
    });
}

#[gpui::test]
fn local_and_remote_profiles_survive_disabling_and_reloading(cx: &mut TestAppContext) {
    use crate::settings::Settings;
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    let providers = [
        (super::OLLAMA, "local", ""),
        ("https://first.invalid/v1", "first-chat", "token-one"),
        ("https://second.invalid/api/v1", "second-chat", "token-two"),
    ];
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.handle(Command::Ai(Action::Configure), w, cx);
            app.handle(Command::Ai(Action::Enable), w, cx);
        });
    });
    for (i, (url, model, key)) in providers.iter().copied().enumerate() {
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                if i > 0 {
                    app.handle(Command::Ai(Action::AddProfile), w, cx);
                }
                app.handle(Command::Ai(Action::Preset(url)), w, cx);
            });
        });
        cx.run_until_parked();
        cx.update(|w, cx| {
            view.update(cx, |app, cx| {
                let fields = app.ai_fields();
                fields.model.update(cx, |e, cx| e.set_value(model, w, cx));
                fields.key.update(cx, |e, cx| e.set_value(key, w, cx));
            });
        });
    }
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.handle(Command::ApplySettings, w, cx);
            for i in [1, 0, 2, 0, 1] {
                app.handle(Command::Ai(Action::SelectProfile(i)), w, cx);
                let profile = app.draft.ai.current();
                let (url, model, key) = providers[i];
                assert_eq!(profile.base_url, url);
                assert_eq!(app.ai_fields().model.read(cx).value().as_str(), model);
                let credentials = app.ai_form.credentials(profile, cx).unwrap();
                let secret = futures_lite::future::block_on(credentials).unwrap();
                assert_eq!(secret.as_deref(), (!key.is_empty()).then_some(key));
            }
            app.handle(Command::ApplySettings, w, cx);
            app.handle(Command::Ai(Action::Enable), w, cx);
            app.handle(Command::ApplySettings, w, cx);
            let reloaded = Settings::load().ai;
            assert!(!reloaded.enabled);
            assert_eq!(reloaded.profiles.len(), 3);
            assert_eq!(reloaded.current().model, "first-chat");
            assert!(!serde_json::to_string(&reloaded).unwrap().contains("token-"));
            for (i, p) in reloaded.profiles.iter().enumerate() {
                assert_eq!(p.has_key_for(&p.base_url), i != 0);
            }
        });
    });
}

#[gpui::test]
fn clickable_words_and_columns_stage_a_mixed_final_draft(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let app = cx.new(|cx| Workspace::new(w, cx));
        view = Some(app.clone());
        Root::new(app, w, cx)
    });
    let view = view.unwrap();
    let old = "Original wording remains. Second sentence here.";
    let new = "Better wording remains. Changed sentence here.";
    cx.simulate_resize(size(px(1050.), px(620.)));
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            app.settings.ai.enabled = true;
            app.load(None, Format::Markdown, old.into(), w, cx);
            app.handle(Command::Ai(Action::Open), w, cx);
            app.finish_ai(app.id, Ok(Review::new(old.into(), 0..old.len(), new)));
        })
    });
    cx.run_until_parked();
    let click_word = |id: &'static str, cx: &mut gpui::VisualTestContext| {
        let bounds = cx.debug_bounds(id).unwrap();
        cx.simulate_click(
            bounds.origin + gpui::point(px(5.), px(8.)),
            Default::default(),
        );
        cx.run_until_parked();
    };
    click_word("ai-text-0", cx);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            let r = app.assistant.review.as_ref().unwrap();
            assert_eq!(r.remaining(), 1);
            assert_eq!(r.accepted(), 0);
            app.handle(Command::Ai(Action::Show(super::Page::Columns)), w, cx);
        })
    });
    cx.run_until_parked();
    let left = cx.debug_bounds("ai-text-4").unwrap();
    let right = cx.debug_bounds("ai-text-5").unwrap();
    assert!(left.right() <= right.left() && right.right() <= px(1050.));
    click_word("ai-text-5", cx);
    cx.update(|w, cx| {
        view.update(cx, |app, cx| {
            assert!(app.assistant.page == super::Page::Final);
            assert_eq!(app.editor.read(cx).value().as_str(), old);
            let expected = "Original wording remains. Changed sentence here.";
            assert_eq!(app.assistant.review.as_ref().unwrap().preview(), expected);
            app.handle(Command::Ai(Action::ApplyReview), w, cx);
            assert_eq!(app.editor.read(cx).value().as_str(), expected);
        })
    });
}
