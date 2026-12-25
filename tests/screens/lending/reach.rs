#![cfg(test)]

use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use crate::support::app::{Answer, App};
use crate::support::command::{command, ended, pids_of_the_engines_of};
use crate::support::engines::{children_of, connections_of};
use crate::support::folder_of;
use crate::support::lent::{HOW_IT_IS_CALLED, Lent, lending};

fn word_at(address: &str) -> TcpListener {
    let listener = TcpListener::bind(address).unwrap();
    listener.set_nonblocking(true).unwrap();
    listener
}

#[test]
fn a_host_that_the_call_does_not_name_is_not_asked() {
    let (address, name) = (word_at("[::1]:0"), word_at("127.0.0.1:0"));
    let ports = [&address, &name].map(|one| one.local_addr().unwrap().port());
    let app = App::of_pages(&[(
        "/",
        &format!(
            "<p>loaded</p><img src='http://[::1]:{}/picture' alt=''><script src='http://localhost:{}/script'></script><script src='http://example.com/script'></script>",
            ports[0], ports[1]
        ),
    )]);
    let mut lent = Lent::beside(&folder_of("lent-another-host"));
    let page = lent.page_at(&app.origin);
    assert_eq!(
        lent.told_by(
            &page,
            "document.body.innerText + performance.getEntriesByType('resource').filter(({ responseStatus }) => responseStatus > 0).length"
        ),
        "loaded0"
    );
    assert!(address.accept().is_err() && name.accept().is_err());
}

#[test]
fn another_port_of_a_host_that_the_call_names_is_asked() {
    let other = App::that_answers(|_| Answer::text("from another port"));
    let app = App::of_pages(&[("/", "<p>a page</p>")]);
    let mut lent = Lent::beside(&folder_of("lent-another-port"));
    let page = lent.page_at(&app.origin);
    let expression = format!(
        "fetch('{}/word').then((answer) => answer.text())",
        other.origin
    );
    assert_eq!(lent.told_by(&page, &expression), "from another port");
}

#[test]
fn a_page_loads_at_each_host_that_the_call_names() {
    let app = App::of_pages(&[("/", "<p>loaded</p>")]);
    let named = app.origin.replace("127.0.0.1", "my-app.localhost");
    let folder = folder_of("lent-two-hosts");
    let mut lent = Lent::of(&mut lending(&folder, &["127.0.0.1", "my-app.localhost"]));
    for origin in [&app.origin, &named] {
        let page = lent.page_at(origin);
        assert_eq!(
            lent.told_by(&page, "location.origin + document.body.innerText"),
            format!("{origin}loaded")
        );
    }
}

#[test]
fn the_lent_engine_connects_to_the_hosts_that_the_call_names_alone() {
    let folder = folder_of("lent-connections");
    let app = App::that_answers(|asked| {
        if asked.path() == "/slow" {
            Answer::text("slow").after(1500)
        } else {
            Answer::page(
                "<p>a page</p><script>const ask = () => fetch('/slow').then(ask); ask()</script>",
            )
        }
    });
    let of_the_app = app.origin.replace("http://", "->");
    let mut lent = Lent::beside(&folder);
    lent.page_at(&app.origin);
    let mut seen = 0;
    for _ in 0..5 {
        let engines = pids_of_the_engines_of(&folder);
        for one in connections_of(&[children_of(&engines), engines].concat()) {
            assert!(one.ends_with(&of_the_app), "{one}");
            seen += 1;
        }
        thread::sleep(Duration::from_secs(1));
    }
    assert!(seen > 0);
}

fn assert_refused(words: &[&str]) {
    let folder = folder_of("lent-wrong");
    let cache = folder.join("cache");
    let ended = ended(
        command(words)
            .env("SCREEN_RENDERER_CACHE", &cache)
            .env("TMPDIR", &folder),
    );
    assert_eq!(ended.status, Some(2), "{words:?}");
    assert!(ended.complained.contains(HOW_IT_IS_CALLED), "{words:?}");
    assert_eq!(folder.read_dir().unwrap().count(), 0, "{words:?}");
}

#[test]
fn a_wrong_call_of_the_lending_is_refused_before_an_engine_is_sought() {
    for words in [
        &["engine"][..],
        &["engine", "--no-sandbox"],
        &["engine", "--reach"],
        &["engine", "--reach", "--no-sandbox"],
        &["engine", "--reach", "127.0.0.1", "--fast"],
        &["engine", "--reach", "127.0.0.1", "localhost"],
    ] {
        assert_refused(words);
    }
}

#[test]
fn a_host_that_is_more_than_a_host_is_refused() {
    for host in [
        "127.0.0.1:4001",
        "http://127.0.0.1",
        "[::1]",
        "a,b",
        "a b",
        ".a",
        "",
    ] {
        assert_refused(&["engine", "--reach", host]);
    }
}

#[test]
fn a_host_of_each_kind_is_taken() {
    let folder = folder_of("lent-each-host");
    for host in ["localhost", "my-app.localhost", "127.0.0.1"] {
        assert!(Lent::of(&mut lending(&folder, &[host])).answers(), "{host}");
    }
}
