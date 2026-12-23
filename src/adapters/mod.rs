mod css;
mod dart;
mod html;
mod jsx;
mod swift;

use crate::types::Subject;

pub type Adapter = fn(&str) -> Result<Vec<Subject>, String>;

pub fn for_extension(ext: &str) -> Option<Adapter> {
    Some(match ext {
        "css" => |t| css::subjects(t, false),
        "scss" => |t| css::subjects(t, true),
        "html" | "htm" => html::subjects,
        "jsx" | "tsx" | "js" | "mjs" => |t| jsx::subjects(t, true),
        "ts" => |t| jsx::subjects(t, false),
        "swift" => |t| Ok(swift::subjects(t)),
        "dart" => |t| Ok(dart::subjects(t)),
        _ => return None,
    })
}
