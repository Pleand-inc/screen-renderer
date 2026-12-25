#![cfg(test)]

use std::path::Path;

use crate::support::app::{Answer, App};
use crate::support::folder_of;
use crate::support::lent::{Lent, Nothing, Page, lending};

const ANOTHER_HOST: &str = "my-app.localhost";

const OF_ANOTHER_HOST: &str =
    "<script>const another = 'http://my-app.localhost:' + location.port;</script>";

fn lent_to_two_hosts(folder: &Path) -> Lent {
    Lent::of(&mut lending(folder, &["127.0.0.1", ANOTHER_HOST]))
}

fn texts_of(lent: &mut Lent, frames: &[Page]) -> Vec<String> {
    let texts = frames
        .iter()
        .map(|frame| lent.told_by(frame, "document.body.innerText.trim()"));
    let mut texts = texts.collect::<Vec<_>>();
    texts.sort();
    texts
}

#[test]
fn a_frame_of_another_site_and_a_sandboxed_one_each_have_a_target() {
    let other = App::that_answers(|_| Answer::page("of another port"));
    let app = App::of_pages(&[
        (
            "/",
            &format!(
                "{OF_ANOTHER_HOST}<script>
                document.write(`<iframe src='${{another}}/first'></iframe><iframe src='${{another}}/second'></iframe>`);
                </script>
                <iframe sandbox='allow-scripts' src='/sandboxed'></iframe>
                <iframe sandbox='allow-scripts allow-same-origin' src='/with-its-origin'></iframe>
                <iframe src='/own'></iframe>
                <iframe src='{}/'></iframe>",
                other.origin
            ),
        ),
        ("/first", "first"),
        ("/second", "second"),
        ("/sandboxed", "sandboxed"),
        ("/with-its-origin", "sandboxed with its origin"),
        ("/own", "own"),
    ]);
    let folder = folder_of("lent-frames");
    let mut lent = lent_to_two_hosts(&folder);
    let page = lent.page_at(&app.origin);
    let frames = lent.frames_of(&page);
    assert_eq!(
        texts_of(&mut lent, &frames),
        ["first", "sandboxed", "second"]
    );
}

#[test]
fn a_frame_in_a_frame_of_another_site_is_a_target_of_the_outer_frame() {
    let app = App::of_pages(&[
        (
            "/",
            &format!(
                "{OF_ANOTHER_HOST}<script>document.write(`<iframe src='${{another}}/outer'></iframe>`);</script>"
            ),
        ),
        (
            "/outer",
            "outer<script>document.write(`<iframe src='http://127.0.0.1:${location.port}/inner'></iframe>`);</script>",
        ),
        ("/inner", "inner"),
    ]);
    let folder = folder_of("lent-frame-in-a-frame");
    let mut lent = lent_to_two_hosts(&folder);
    let page = lent.page_at(&app.origin);
    let outer = lent.frames_of(&page);
    assert_eq!(texts_of(&mut lent, &outer), ["outer"]);
    let inner = lent.frames_of(&outer[0]);
    assert_eq!(texts_of(&mut lent, &inner), ["inner"]);
}

#[test]
fn a_frame_that_is_kept_apart_takes_each_size_that_the_page_gives_it() {
    let words = "some words of a text ".repeat(40);
    let frame = format!(
        "<p>{words}</p><script>
        const text = document.querySelector('p');
        const tell = () => parent.postMessage([innerWidth, innerHeight, text.offsetHeight], '*');
        new ResizeObserver(tell).observe(text);
        addEventListener('resize', tell);
        </script>"
    );
    let app = App::of_pages(&[
        (
            "/",
            &format!(
                "<style>iframe {{ display: block; border: 0; width: 100%; height: 10px }}</style>{OF_ANOTHER_HOST}<script>
                const told = [];
                addEventListener('message', ({{ data, source }}) => {{
                    const frames = [...document.querySelectorAll('iframe')];
                    const place = frames.findIndex(({{ contentWindow }}) => contentWindow === source);
                    told[place] = data;
                    frames[place].style.height = `${{data[2]}}px`;
                }});
                const fits = ([width, height, needed]) => width === innerWidth && height === needed;
                async function sizes() {{
                    const end = Date.now() + 10_000;
                    while (Date.now() < end && !(told.length === 2 && told.every(fits)))
                        await new Promise((resolve) => setTimeout(resolve, 20));
                    return told.every(fits) ? told.map(([width]) => width).join(' ') : JSON.stringify(told);
                }}
                document.write(`<iframe src='${{another}}/text'></iframe>`);
                </script><iframe sandbox='allow-scripts' src='/text'></iframe>"
            ),
        ),
        ("/text", &frame),
    ]);
    let folder = folder_of("lent-sizes");
    let mut lent = lent_to_two_hosts(&folder);
    let page = lent.page_at(&app.origin);
    for width in [1200, 360].repeat(5) {
        let params = format!(
            r#"{{"width": {width}, "height": 900, "deviceScaleFactor": 1, "mobile": false}}"#
        );
        lent.ask::<Nothing>("Emulation.setDeviceMetricsOverride", &page.parts(&params));
        assert_eq!(lent.told_by(&page, "sizes()"), format!("{width} {width}"));
    }
}
