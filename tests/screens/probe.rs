#![cfg(test)]

use crate::support::app::App;
use crate::support::command::{comparing, ended, hovering};
use crate::support::told::{Drawn, Told};
use crate::support::{Drawing, Trial, folder_of};

const VARIANTS: [&str; 6] = ["base", "ignore", "bounds", "create", "blank", "position"];

fn noted(body: &str) -> String {
    format!(
        "{body}<script>const sent = (what) => fetch(`/e?${{what}},${{Math.round(performance.now())}},${{Date.now()}}`); sent('start'); addEventListener('load', () => sent('load')); for (const kind of ['mousemove', 'mouseover', 'mouseout', 'pointerenter']) document.addEventListener(kind, (event) => sent(`${{kind}},${{event.clientX}},${{event.clientY}},${{event.isTrusted}},${{event.target.tagName}}`), true)</script>"
    )
}

fn page(word: &str) -> String {
    noted(&format!(
        "<style>a {{ display: block; width: 100px; height: 40px; background: rgb(0, 0, 0) }} a:hover {{ background: rgb(255, 0, 0) }}</style><a href=/x></a><p>{word}</p>"
    ))
}

fn compared(variant: &str) {
    let trial = Trial::of(
        App::of_pages(&[("/", &page("One"))]),
        App::of_pages(&[("/", &page("Two"))]),
    )
    .with_hovers();
    let folder = folder_of(&format!("probe-compare-{variant}"));
    let done = ended(comparing(&folder, &trial.request()).env("SCREEN_RENDERER_PROBE", variant));
    println!(
        "== compare {variant} status {:?}\n{}\n{}\nbefore {:?}\nafter {:?}",
        done.status,
        done.said,
        done.complained,
        trial.before.asked_for(),
        trial.after.asked_for()
    );
    if folder.join("out/materials.json").exists() {
        let told = Told::read(folder.join("out"));
        for change in &told.materials.changes {
            let red = |path: &str| told.picture(path).has([255, 0, 0]);
            println!(
                "change {} before red {} after red {}",
                change.state,
                red(&change.pictures.before),
                red(&change.pictures.after)
            );
        }
        for hover in &told.materials.hovers {
            println!(
                "hover rest red {} hover red {}",
                told.picture(&hover.pictures.rest).has([255, 0, 0]),
                told.picture(&hover.pictures.hover).has([255, 0, 0])
            );
        }
    }
}

fn menu(variant: &str) {
    let drawing = Drawing::of_body(&noted(
        "<style>a, button, span { all: unset; display: inline-block; width: 80px; height: 20px }</style><a href=/1 id=opens>Menu</a> <a href=/2>Next</a> <button>Two</button> <button>Second</button> <span role=button>Three</span> <span role=button>Third</span><div id=menu style='display: none'>Opened</div><script>opens.onmouseenter = () => { menu.style.display = 'block' }</script>",
    ));
    let folder = folder_of(&format!("probe-menu-{variant}"));
    let done = ended(hovering(&folder, &drawing.request()).env("SCREEN_RENDERER_PROBE", variant));
    println!(
        "== menu {variant} status {:?}\n{}\n{}\nasked {:?}",
        done.status,
        done.said,
        done.complained,
        drawing.app.asked_for()
    );
    if folder.join("out/materials.json").exists() {
        let drawn = Drawn::read(folder.join("out"));
        println!("hovered {:?}", drawn.texts());
    }
}

#[test]
fn probe_the_pointer() {
    for variant in VARIANTS {
        compared(variant);
        menu(variant);
    }
    assert_eq!(VARIANTS, [""; 6]);
}
