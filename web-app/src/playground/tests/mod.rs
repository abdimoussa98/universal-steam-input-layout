mod aiming;
mod company;
mod effort;
mod exits;
mod felt;
mod hands;
mod hardware;
mod labels;
mod lines;
mod rail;
mod recipes;
mod story;
mod surfaces;
mod told;
mod waits;
mod walking;

use crate::demo::Layout;
use std::sync::Arc;

fn goals(table: &hands::Table) -> impl Iterator<Item = &'static str> + use<> {
    table
        .play
        .chips
        .iter()
        .map(|chip| chip.goal)
        .filter(|goal| *goal != "base")
        .collect::<Vec<_>>()
        .into_iter()
}

/// The same check on every layout, each on a thread of its own: playing every scene takes a while.
/// A browser has no threads, so a test that uses this is a native one, without `wasm_bindgen_test`.
fn on_each_layout(check: impl Fn(usize, &Arc<Layout>) + Sync) {
    let layouts = Layout::catalog().unwrap();
    std::thread::scope(|scope| {
        for (index, layout) in layouts.iter().enumerate() {
            let check = &check;
            scope.spawn(move || check(index, layout));
        }
    });
}

mod navigation;
