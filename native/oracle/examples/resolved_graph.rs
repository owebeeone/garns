//! Source-to-graph JSON example. The logical source path is explicit so output
//! identity does not accidentally depend on the checkout's physical location.

use garns_resolver::resolved_graph::{RootRequest, resolve_program};
use garns_syntax::Parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let input = args
        .next()
        .ok_or("usage: resolved_graph INPUT LOGICAL_PATH ROOT_COMPONENT...")?;
    let logical_path = args.next().ok_or("missing logical source path")?;
    let selector: Vec<_> = args.collect();
    let parser = Parser::embedded().map_err(std::io::Error::other)?;
    let files = vec![(logical_path.clone(), std::fs::read_to_string(input)?)];
    let roots = vec![RootRequest {
        file: logical_path,
        selector,
    }];
    let graph = resolve_program(&parser, &files, &roots, 128)?;
    print!("{}", graph.to_json()?);
    Ok(())
}
