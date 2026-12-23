#[path = "common/cases.rs"]
mod cases;
use apple_design_lint::{config::Config, lint::lint_text, types::Finding};
use cases::{wrap, CASES};

fn lint(file: &str, code: &str) -> Vec<Finding> {
    let ext = file.rsplit('.').next().unwrap();
    lint_text(code, ext, file, &Config::default()).unwrap_or_else(|e| panic!("{e}: {code}"))
}

fn count(file: &str, code: &str, rule: &str) -> usize {
    lint(file, code).iter().filter(|f| f.rule.id() == rule).count()
}

fn found(file: &str, code: &str) -> Vec<(&'static str, usize)> {
    lint(file, code).iter().map(|f| (f.rule.id(), f.line)).collect()
}

#[test]
fn every_case_is_reported_once_when_bad_and_never_when_good() {
    let mut wrong = vec![];
    for c in CASES {
        let [bad, good] = [c.bad, c.good].map(|code| count(c.file, &wrap(c.stack).replace("@@", code), c.rule));
        if (bad, good) != (1, 0) {
            wrong.push(format!("{} {}: bad {bad}, good {good}", c.stack, c.rule));
        }
    }
    assert!(wrong.is_empty(), "{} of {} cases:\n{}", wrong.len(), CASES.len(), wrong.join("\n"));
}

#[test]
fn contrast_is_reported_for_known_colors_and_silent_when_the_background_is_unknown() {
    let pair = |bg: &str| count("a.css", &format!(".a {{ color: #aaa; {bg} }}"), "contrast");
    assert_eq!(pair("background: #fff"), 1);
    assert_eq!(pair("background: hsl(0 0% 100%) !important"), 1);
    for unknown in ["", "background: var(--bg)", "background: url(a.png) #fff", "background: rgb(255 255 255 / 50%)"] {
        assert_eq!(pair(unknown), 0, "{unknown}");
    }
}

#[test]
fn contrast_asks_3_of_large_or_bold_text_and_4_5_of_the_rest() {
    let css = |extra: &str| count("a.css", &format!(".a {{ color: #808080; background: #fff; {extra} }}"), "contrast");
    assert_eq!(css("font-size: 17px"), 1);
    assert_eq!(css("font-size: 20px"), 0);
    assert_eq!(css("font-weight: bold"), 0);
}

#[test]
fn a_control_under_the_minimum_is_an_error_and_under_the_default_a_warning() {
    let severity = |h: u32| -> Vec<String> {
        lint("a.css", &format!("button {{ height: {h}px }}")).iter().map(|f| format!("{:?}", f.severity)).collect()
    };
    assert_eq!(severity(27), ["Error"]);
    assert_eq!(severity(28), ["Warning"]);
    assert!(severity(44).is_empty());
}

#[test]
fn parts_of_a_button_checkboxes_and_minimum_heights_are_not_touch_targets() {
    assert_eq!(count("a.css", "button { height: 20px }", "touch-target"), 1);
    for css in [
        ".button-icon { height: 16px }",
        ".btn::before { height: 2px }",
        "input[type=\"checkbox\"] { height: 16px }",
        "button { min-height: 20px }",
        "button { height: 20px; min-height: 44px }",
    ] {
        assert_eq!(count("a.css", css, "touch-target"), 0, "{css}");
    }
}

#[test]
fn css_comments_font_faces_and_nested_media_are_read_correctly() {
    assert!(lint("a.css", "/* .a { font-size: 9px } */ @font-face { font-weight: 100 900; font-family: \"a;}\" }").is_empty());
    assert_eq!(found("a.css", "@media print {\n.a { font-size: 9px }\n}"), [("min-font-size", 2)]);
    assert_eq!(found("a.scss", ".a {\n  // note: it's 9px\n  @media print {\n    font-size: 9px;\n  }\n}"), [("min-font-size", 4)]);
    assert!(lint("a.scss", "$m: (a: 1, b: 2);\n.a-#{$m} { width: calc(1px + #{$x}); @include b; }").is_empty());
}

#[test]
fn an_icon_button_is_only_reported_when_nothing_could_label_it() {
    let jsx = |code: &str| {
        count("a.tsx", &format!("import {{ X }} from 'lucide-react'; const A = () => {code};"), "icon-button-label")
    };
    for bad in [
        "<button><X /></button>",
        "<button aria-label=\"\"><X /></button>",
        "<button><img src=\"a.png\" alt=\"\" /></button>",
    ] {
        assert_eq!(jsx(bad), 1, "{bad}");
    }
    for good in [
        "<button><img src=\"a.png\" alt=\"Close\" /></button>",
        "<button><X /> Close</button>",
        "<button><X /><span className=\"sr-only\">Close</span></button>",
        "<button>{children}</button>",
        "<button {...props}><X /></button>",
        "<button><X /><Tooltip /></button>",
    ] {
        assert_eq!(jsx(good), 0, "{good}");
    }
}

#[test]
fn lines_are_right_inside_an_html_style_block() {
    assert_eq!(found("a.html", "<html>\n<style>\n.a {\n  font-size: 9px;\n}\n</style>\n</html>"), [("min-font-size", 4)]);
}

#[test]
fn a_style_kept_in_a_constant_is_read_once_where_it_is_written() {
    let code = "const s = {\n  fontSize: 9,\n};\nconst A = () => <><p style={s}>x</p><p style={s}>y</p></>;";
    assert_eq!(found("a.tsx", code), [("min-font-size", 2)]);
}

#[test]
fn react_native_scaling_caps_and_pressable_style_functions() {
    let cap = |n: &str| count("a.tsx", &format!("const A = () => <Text maxFontSizeMultiplier={{{n}}}>x</Text>;"), "text-scaling-disabled");
    assert_eq!(cap("1.2"), 1);
    assert_eq!(cap("0"), 0);
    let code = "const A = () => <Pressable style={({ pressed }) => [{ height: 20 }, pressed && { opacity: 0.5 }]}><Text>Go</Text></Pressable>;";
    assert_eq!(count("a.tsx", code, "touch-target"), 1);
}

#[test]
fn swiftui_a_fixed_system_size_is_a_warning() {
    let f = lint("A.swift", "Text(\"x\").font(.system(size: 17))");
    assert_eq!(f.len(), 1);
    assert_eq!((f[0].rule.id(), format!("{:?}", f[0].severity)), ("text-scaling-disabled", "Warning".into()));
}

#[test]
fn swiftui_symbols_comments_and_strings_are_not_text_styles() {
    assert_eq!(count("A.swift", "Text(\"x\").font(.system(size: 9))", "min-font-size"), 1);
    assert!(lint("A.swift", "Image(systemName: \"star\").font(.system(size: 9))").is_empty());
    assert!(lint("A.swift", "// Text(\"é\").font(.system(size: 9))\n/* .font(.system(size: 9)) */\nlet s = \"é.font(.system(size: 9))\"").is_empty());
}

#[test]
fn swiftui_labeled_padded_and_larger_buttons_are_left_alone() {
    let s = |code: &str, rule: &str| count("A.swift", code, rule);
    assert_eq!(s("Button { } label: { Image(systemName: \"x\") }", "icon-button-label"), 1);
    for good in [
        "Button(\"Add\", systemImage: \"plus\") { add() }",
        "Button { } label: { Label(\"Add\", systemImage: \"plus\") }",
        "Button { } label: { CustomIcon() }",
        "Button { } label: { Image(systemName: \"x\").accessibilityLabel(\"Close\") }",
    ] {
        assert_eq!(s(good, "icon-button-label"), 0, "{good}");
    }
    assert_eq!(s("Button { } label: { Text(\"x\").frame(height: 20) }", "touch-target"), 1);
    assert_eq!(s("Button { } label: { Text(\"x\").frame(height: 20).padding(12) }", "touch-target"), 0);
    assert_eq!(s("Button { } label: { Icon().frame(width: 20, height: 20).frame(width: 44, height: 44) }", "touch-target"), 0);
}

#[test]
fn swiftui_only_an_upper_text_size_limit_is_reported() {
    let s = |code: &str| count("A.swift", code, "text-scaling-disabled");
    assert_eq!(s("A().dynamicTypeSize(...DynamicTypeSize.xLarge)"), 1);
    assert_eq!(s("A().dynamicTypeSize(.small ... .xxLarge)"), 1);
    assert_eq!(s("A().dynamicTypeSize(DynamicTypeSize.large...)"), 0);
}

#[test]
fn flutter_button_styles_theme_colors_and_labeled_icons() {
    let d = |code: &str, rule: &str| count("a.dart", code, rule);
    assert_eq!(d("final s = ElevatedButton.styleFrom(minimumSize: Size(64, 24));", "touch-target"), 0);
    assert_eq!(d("final s = ElevatedButton.styleFrom(fixedSize: const Size(64, 24));", "touch-target"), 1);
    assert_eq!(d("final s = ElevatedButton.styleFrom(foregroundColor: Colors.white, backgroundColor: Color(0xFFFFCC00));", "contrast"), 1);
    assert_eq!(d("final c = ColorScheme.light(primary: Color(0xFF336699));", "hardcoded-color"), 0);
    assert_eq!(d("IconButton(icon: Icon(Icons.add), onPressed: f)", "icon-button-label"), 1);
    assert_eq!(d("IconButton(icon: Icon(Icons.add, semanticLabel: 'Add'), onPressed: f)", "icon-button-label"), 0);
    assert_eq!(d("Semantics(label: 'Add', child: IconButton(icon: Icon(Icons.add), onPressed: f))", "icon-button-label"), 0);
    assert!(lint("a.dart", "// TextStyle(fontSize: 9)\nfinal s = 'TextStyle(fontSize: 9)';").is_empty());
}

#[test]
fn swift_and_dart_report_the_line_of_the_value() {
    assert_eq!(found("A.swift", "Text(\"x\")\n  .bold()\n  .fontWeight(.thin)"), [("thin-font-weight", 3)]);
    assert_eq!(found("a.dart", "TextStyle(\n  height: 1,\n  fontSize: 9,\n)"), [("min-font-size", 3)]);
}
