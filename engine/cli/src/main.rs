//! fontgraft: the engine on the command line. It reads files and writes files, nothing else.
use fontgraft_core::api::Session;
use fontgraft_core::json::{q, Json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "fontgraft builds a coding font out of parts of several fonts.

  fontgraft look FONT [LICENCE.txt]        what is in a font, and what its licence allows (of a collection: one line for each font)
  fontgraft make RECIPE.json [FOLDER]      builds all styles, with the licences, into FOLDER (or the name of the font)
  fontgraft mix RECIPE.json OUT.ttf [STYLE]   only one style: regular, bold, italic, bolditalic
  fontgraft ask RECIPE.json QUESTION.json  the raw question of the page, for tests

A recipe is the same text that the page saves. Its list \"fonts\" names the files:
  { \"fonts\": [\"Letters-Regular.ttf\", { \"file\": \"Icons.ttf\", \"licence\": \"LICENSE.txt\" }],
    \"name\": \"Palm Mono\", \"letters\": { \"font\": [1] }, \"groups\": [{ \"font\": 2, \"icons\": \"mono\" }] }
A font out of a collection: { \"file\": \"All.ttc\", \"index\": 2 }, counted from 0.
Add \"checked\": true when a licence is not clear and you have read it yourself.";

/// The list of the page: words that makers keep for themselves and do not write into their fonts.
const KEPT: &str = include_str!("../../../page/fonts/fonts.json");
fn start() -> Session {
    let mut s = Session::default();
    s.ask(&format!("{{\"do\":\"kept\",\"list\":{}}}", Json::read(KEPT).unwrap_or(Json::Null).get("reserved").write()));
    s
}
fn open(s: &mut Session, path: &Path, licence: Option<&Path>, index: usize) -> Result<String, String> {
    s.input = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = match licence { Some(l) => std::fs::read_to_string(l).map_err(|e| format!("{}: {e}", l.display()))?, None => String::new() };
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let a = s.ask(&format!("{{\"do\":\"open\",\"file\":{},\"index\":{index},\"licence\":{}}}", q(&name), q(&text)));
    if a.starts_with("{\"error\"") { Err(format!("{}: {a}", path.display())) } else { Ok(a) }
}
fn recipe(s: &mut Session, path: &str) -> Result<(String, Json), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let j = Json::read(&text).ok_or(format!("{path}: this is not correct JSON"))?;
    let here = Path::new(path).parent().unwrap_or(Path::new("."));
    for f in j.get("fonts").list() {
        let file = f.str().or(f.get("file").str()).ok_or("\"fonts\" needs file names")?;
        let licence = f.get("licence").str().map(|l| here.join(l));
        open(s, &here.join(file), licence.as_deref(), f.get("index").uint().unwrap_or(0))?;
    }
    Ok((text, j))
}
fn run(a: &[String]) -> Result<bool, String> {
    let mut s = start();
    match (a.first().map(|x| x.as_str()), a.len()) {
        (Some("look"), 2..=3) => {
            let ask = |s: &mut Session, i: usize| open(s, Path::new(&a[1]), a.get(2).map(Path::new), i);
            let first = ask(&mut s, 0)?;
            let n = Json::read(&first).and_then(|j| j.get("fonts_in_file").uint()).unwrap_or(1);
            println!("{first}");
            for i in 1..n { println!("{}", ask(&mut s, i).unwrap_or_else(|e| e)); }
        }
        (Some("make"), 2..=3) => {
            let (text, j) = recipe(&mut s, &a[1])?;
            let r = s.ask(&format!("{{\"do\":\"make\",\"checked\":{},\"recipe\":{text}}}", j.get("checked").yes()));
            println!("{r}");
            if s.files.is_empty() { return Ok(false); }
            let to = a.get(2).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(s.files[0].0.trim_end_matches(".zip")));
            for (name, bytes) in &s.files[1..] {
                let p = to.join(name);
                std::fs::create_dir_all(p.parent().unwrap_or(&to)).and_then(|_| std::fs::write(&p, bytes)).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            if j.get("zip").yes() { std::fs::write(to.join(&s.files[0].0), &s.files[0].1).map_err(|e| e.to_string())?; }
        }
        (Some("mix"), 3..=4) => {
            let (text, j) = recipe(&mut s, &a[1])?;
            let style = a.get(3).map_or("regular", |x| x.as_str());
            let only = j.get("only").str().map(|o| format!(",\"only\":{}", q(o))).unwrap_or_default();
            let t = std::time::Instant::now();
            let r = s.ask(&format!("{{\"do\":\"mix\",\"test\":{},\"style\":{}{only},\"recipe\":{text}}}", !j.get("fast").yes(), q(style)));
            eprintln!("{:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
            println!("{r}");
            let Some(f) = s.files.first() else { return Ok(false) };
            std::fs::write(&a[2], &f.1).map_err(|e| format!("{}: {e}", a[2]))?;
        }
        (Some("ask"), 3) => {
            recipe(&mut s, &a[1])?;
            let question = std::fs::read_to_string(&a[2]).map_err(|e| format!("{}: {e}", a[2]))?;
            println!("{}", s.ask(&question));
        }
        _ => { println!("{HELP}"); return Ok(a.is_empty() || a[0] == "help" || a[0] == "--help"); }
    }
    Ok(true)
}
fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => { eprintln!("{e}"); ExitCode::from(2) }
    }
}
