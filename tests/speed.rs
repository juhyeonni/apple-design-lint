mod common;
use common::{project, run};
use std::time::{Duration, Instant};

const RUNS: usize = 21;
const LIMIT: Duration = Duration::from_millis(20);

#[test]
fn one_file_of_500_lines_is_checked_in_20_ms_from_a_fresh_start() {
    let item = "      <button className=\"text-[9px] size-6\" style={{ color: '#aaa', background: '#fff' }}>\n        <X />\n      </button>\n";
    let code = format!("import {{ X }} from 'lucide-react';\nexport const A = () => (\n    <div>\n{}    </div>\n);\n", item.repeat(165));
    assert_eq!(code.lines().count(), 500);
    let dir = project(&[("a.tsx", &code)]);
    assert!(run(dir.path(), &["a.tsx"]).out.contains("touch-target"));
    let mut times: Vec<_> = (0..RUNS)
        .map(|_| {
            let start = Instant::now();
            run(dir.path(), &["a.tsx"]);
            start.elapsed()
        })
        .collect();
    times.sort();
    println!("median {:?}", times[RUNS / 2]);
    assert!(times[RUNS / 2] <= LIMIT, "median {:?}", times[RUNS / 2]);
}
