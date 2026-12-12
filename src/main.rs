#[macro_use]
extern crate serde_derive;
#[macro_use]
extern crate serde_json;

mod fetcher;

use crate::fetcher::{CodeDefinition, Problem};
use regex::Regex;
use std::env;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;

use futures::executor::ThreadPool;
use futures::executor::block_on;
use futures::future::join_all;
use futures::stream::StreamExt;
use futures::task::SpawnExt;
extern crate dotenv;
use std::sync::{Arc, Mutex};

/// main() helps to generate the submission template .rs
fn main() {
    dotenv::dotenv().ok();

    println!("Welcome to leetcode-rust system.\n");
    let mut command_arg = {
        let args: Vec<String> = env::args().skip(1).collect();
        if args.is_empty() {
            None
        } else {
            Some(args.join(" "))
        }
    };
    let mut initialized_ids = get_initialized_ids();
    loop {
        if command_arg.is_none() {
            println!(
                "Please enter a frontend problem id, \n\
            or \"random\" to generate a random one, \n\
            or \"solve $i\" to move problem to solution/, \n\
            or \"all\" to initialize all problems \n"
            );
        }
        let mut is_random = false;
        let mut is_solving = false;
        let mut id: u32 = 0;
        let is_one_shot = command_arg.is_some();
        let id_arg = if let Some(arg) = command_arg.take() {
            arg
        } else {
            let mut id_arg = String::new();
            io::stdin()
                .read_line(&mut id_arg)
                .expect("Failed to read line");
            id_arg.trim().to_string()
        };

        let random_pattern = Regex::new(r"^random$").unwrap();
        let solving_pattern = Regex::new(r"^solve (\d+)$").unwrap();
        let all_pattern = Regex::new(r"^all$").unwrap();

        if random_pattern.is_match(&id_arg) {
            println!("You select random mode.");
            id = generate_random_id(&initialized_ids);
            is_random = true;
            println!("Generate random problem: {}", id);
        } else if solving_pattern.is_match(&id_arg) {
            // solve a problem
            // move it from problem/ to solution/
            is_solving = true;
            id = solving_pattern
                .captures(&id_arg)
                .unwrap()
                .get(1)
                .unwrap()
                .as_str()
                .parse()
                .unwrap();
            deal_solving(&id);
            break;
        } else if all_pattern.is_match(&id_arg) {
            // deal all problems
            let pool = ThreadPool::new().unwrap();
            let mut tasks = vec![];
            let problems = fetcher::get_problems().unwrap();
            let mut mod_file_addon = Arc::new(Mutex::new(vec![]));
            for problem_stat in problems.stat_status_pairs {
                if initialized_ids.contains(&problem_stat.stat.frontend_question_id) {
                    continue;
                }
                let mod_file_addon = mod_file_addon.clone();
                tasks.push(
                    pool.spawn_with_handle(async move {
                        let problem = fetcher::get_problem_async(problem_stat).await;
                        if problem.is_none() {
                            return;
                        }
                        let problem = problem.unwrap();
                        let code = problem.code_definition.iter().find(|&d| d.value == "rust");
                        if code.is_none() {
                            println!("Problem {} has no rust version.", problem.question_id);
                            return;
                        }
                        // not sure this can be async
                        async {
                            mod_file_addon.lock().unwrap().push(format!(
                                "p{:04}_{}",
                                problem.question_id,
                                problem.title_slug.replace("-", "_")
                            ));
                        }
                        .await;
                        let code = code.unwrap();
                        // not sure this can be async
                        // maybe should use async-std io
                        async { deal_problem(&problem, code, false) }.await
                    })
                    .unwrap(),
                );
            }
            block_on(join_all(tasks));
            let mod_names = mod_file_addon.lock().unwrap();
            if !mod_names.is_empty() {
                insert_mods_sorted("./src/problem/mod.rs", &mod_names);
            }
            break;
        } else {
            id = id_arg
                .parse::<u32>()
                .unwrap_or_else(|_| panic!("not a number: {}", id_arg));
            if initialized_ids.contains(&id) {
                println!("The problem you chose has been initialized in problem/");
                if is_one_shot {
                    break;
                }
                continue;
            }
        }

        let problem = fetcher::get_problem(id).unwrap_or_else(|| {
            panic!(
                "Error: failed to get problem #{} \
                 (The problem may be paid-only or may not be exist).",
                id
            )
        });
        let code = problem.code_definition.iter().find(|&d| d.value == "rust");
        if code.is_none() {
            println!("Problem {} has no rust version.", id);
            initialized_ids.push(problem.question_id);
            if is_one_shot {
                break;
            }
            continue;
        }
        let code = code.unwrap();
        deal_problem(&problem, code, true);
        break;
    }
}

fn generate_random_id(except_ids: &[u32]) -> u32 {
    use rand::Rng;
    use std::fs;
    let mut rng = rand::thread_rng();
    loop {
        let res: u32 = rng.gen_range(1, 1106);
        if !except_ids.contains(&res) {
            return res;
        }
        println!(
            "Generate a random num ({}), but it is invalid (the problem may have been solved \
             or may have no rust version). Regenerate..",
            res
        );
    }
}

fn get_initialized_ids() -> Vec<u32> {
    let content = fs::read_to_string("./src/problem/mod.rs").unwrap();
    let id_pattern = Regex::new(r"p(\d{4})_").unwrap();
    id_pattern
        .captures_iter(&content)
        .map(|x| x.get(1).unwrap().as_str().parse().unwrap())
        .collect()
}

fn parse_extra_use(code: &str) -> String {
    let mut extra_use_line = String::new();
    // a linked-list problem
    if code.contains("pub struct ListNode") {
        extra_use_line.push_str("\nuse crate::util::linked_list::{ListNode, to_list};")
    }
    if code.contains("pub struct TreeNode") {
        extra_use_line.push_str("\nuse crate::util::tree::{TreeNode, to_tree};")
    }
    if code.contains("pub struct Point") {
        extra_use_line.push_str("\nuse crate::util::point::Point;")
    }
    extra_use_line
}

fn parse_problem_link(problem: &Problem) -> String {
    format!("https://leetcode.com/problems/{}/", problem.title_slug)
}

fn parse_discuss_link(problem: &Problem) -> String {
    format!(
        "https://leetcode.com/problems/{}/discuss/?currentPage=1&orderBy=most_votes&query=",
        problem.title_slug
    )
}

fn insert_return_in_code(return_type: &str, code: &str) -> String {
    let re = Regex::new(r"\{[\s\n]+\}").unwrap();

    match return_type {
        "ListNode" => re
            .replace(code, "{\n        Some(Box::new(ListNode::new(0)))\n    }")
            .to_string(),
        "ListNode[]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "TreeNode" => re
            .replace(
                code,
                "{\n        Some(Rc::new(RefCell::new(TreeNode::new(0))))\n    }",
            )
            .to_string(),
        "boolean" => re.replace(code, "{\n        false\n    }").to_string(),
        "character" => re.replace(code, "{\n        '0'\n    }").to_string(),
        "character[][]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "double" => re.replace(code, "{\n        0f64\n    }").to_string(),
        "double[]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "int[]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "long" => re.replace(code, "{\n        0i64\n    }").to_string(),
        "long[]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "long[][]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "integer" => re.replace(code, "{\n        0\n    }").to_string(),
        "integer[]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "integer[][]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<String>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<TreeNode>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<boolean>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<double>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<integer>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<string>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<long>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<list<integer>>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<list<string>>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<list<long>>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "list<list<string>>" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "null" => code.to_string(),
        "string" => re
            .replace(code, "{\n        String::new()\n    }")
            .to_string(),
        "string[]" => re.replace(code, "{\n        vec![]\n    }").to_string(),
        "void" => code.to_string(),
        "NestedInteger" => code.to_string(),
        "Node" => code.to_string(),
        _ => {
            println!("Unknown return type: {}", return_type);
            code.to_string()
        }
    }
}

fn build_desc(content: &str) -> String {
    // Remove HTML tags (with or without attributes) — handles <tag>, </tag>, <tag attr="...">, <tag />
    let re_tag = Regex::new(r"</?[a-zA-Z][^>]*>").unwrap();
    // Replace <sup> with ^ (keep this specific one)
    let content = content.replace("<sup>", "^").replace("</sup>", "");
    let content = re_tag.replace_all(&content, "");

    // HTML entities
    let content = content
        .replace("&amp;", "&")
        .replace("&nbsp;", " ")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&quot;", "\"")
        .replace("&minus;", "-")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&frasl;", "/")
        .replace("&le;", "\u{2264}") // ≤
        .replace("&ge;", "\u{2265}") // ≥
        .replace("&ldquo;", "\u{201c}") // "
        .replace("&rdquo;", "\u{201d}") // "
        .replace("&thinsp;", " ");

    // Collapse multiple newlines and format as comment lines
    let content = content.replace("\n\n", "\n").replace("\n", "\n * ");

    content.to_string()
}

fn deal_solving(id: &u32) {
    // scan problem/ for a file matching p{id:04}_*.rs (no network needed)
    let problem_dir = Path::new("./src/problem");
    let prefix = format!("p{:04}_", id);
    let mut file_name: Option<String> = None;
    for entry in fs::read_dir(problem_dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with(&prefix) && name.ends_with(".rs") {
            file_name = Some(name.trim_end_matches(".rs").to_string());
            break;
        }
    }
    let file_name = file_name.unwrap_or_else(|| {
        panic!("problem #{} does not exist in problem/", id);
    });
    let file_path = problem_dir.join(format!("{}.rs", file_name));
    // build solution name by replacing prefix 'p' with 's'
    let solution_name = format!("s{}", &file_name[1..]);
    let solution_path = Path::new("./src/solution").join(format!("{}.rs", solution_name));
    if solution_path.exists() {
        panic!("solution exists");
    }
    // rename/move file
    fs::rename(&file_path, &solution_path).unwrap();
    // remove from problem/mod.rs
    remove_mod_sorted("./src/problem/mod.rs", &file_name);
    // insert into solution/mod.rs
    insert_mods_sorted("./src/solution/mod.rs", &[&solution_name]);
}

fn mod_sort_key(line: &str) -> &str {
    line.strip_prefix("mod ")
        .and_then(|s| s.strip_suffix(';'))
        .unwrap_or(line)
}

fn format_mod_lines(mut lines: Vec<String>) -> String {
    lines.sort_by(|a, b| mod_sort_key(a).cmp(mod_sort_key(b)));
    lines.dedup();
    if lines.is_empty() {
        "\n".to_string()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}

fn read_mod_lines(mod_file: &Path) -> Vec<String> {
    fs::read_to_string(mod_file)
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

fn insert_mods_sorted<P: AsRef<Path>, S: AsRef<str>>(mod_file: P, mod_names: &[S]) {
    let mod_file = mod_file.as_ref();
    let mut lines = read_mod_lines(mod_file);
    for mod_name in mod_names {
        lines.push(format!("mod {};", mod_name.as_ref()));
    }
    fs::write(mod_file, format_mod_lines(lines)).unwrap();
}

fn remove_mod_sorted<P: AsRef<Path>>(mod_file: P, mod_name: &str) {
    let mod_file = mod_file.as_ref();
    let target_line = format!("mod {};", mod_name);
    let lines: Vec<String> = read_mod_lines(mod_file)
        .into_iter()
        .filter(|line| *line != target_line)
        .collect();
    fs::write(mod_file, format_mod_lines(lines)).unwrap();
}

fn deal_problem(problem: &Problem, code: &CodeDefinition, write_mod_file: bool) {
    let file_name = format!(
        "p{:04}_{}",
        problem.question_id,
        problem.title_slug.replace("-", "_")
    );
    let file_path = Path::new("./src/problem").join(format!("{}.rs", file_name));
    if file_path.exists() {
        panic!("problem already initialized");
    }

    let template = fs::read_to_string("./template.rs").unwrap();
    let source = template
        .replace("__PROBLEM_TITLE__", &problem.title)
        .replace("__PROBLEM_DESC__", &build_desc(&problem.content))
        .replace(
            "__PROBLEM_DEFAULT_CODE__",
            &insert_return_in_code(&problem.return_type, &code.default_code),
        )
        .replace("__PROBLEM_ID__", &format!("{:0>4}", problem.question_id))
        .replace("__EXTRA_USE__", &parse_extra_use(&code.default_code))
        .replace("__PROBLEM_LINK__", &parse_problem_link(problem))
        .replace("__DISCUSS_LINK__", &parse_discuss_link(problem));

    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&file_path)
        .unwrap();

    file.write_all(source.as_bytes()).unwrap();
    drop(file);

    if write_mod_file {
        insert_mods_sorted("./src/problem/mod.rs", &[&file_name]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_mod_file(name: &str, content: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "leetcode_rust_{}_{}_{}.rs",
            name,
            std::process::id(),
            nanos
        ));
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn test_insert_into_empty_mod_file() {
        let path = temp_mod_file("empty_insert", "\n");
        insert_mods_sorted(&path, &["p2752_example"]);
        assert_eq!(fs::read_to_string(&path).unwrap(), "mod p2752_example;\n");
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_insert_keeps_rustfmt_order() {
        let path = temp_mod_file(
            "sorted_insert",
            "mod s2751_robot_collisions;\nmod s2855_minimum_right_shifts;\n",
        );
        insert_mods_sorted(&path, &["s2752_foo", "s0001_two_sum", "s2752_foo"]);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "mod s0001_two_sum;\nmod s2751_robot_collisions;\nmod s2752_foo;\nmod s2855_minimum_right_shifts;\n"
        );
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_mod_sort_key_ignores_semicolon() {
        let formatted = format_mod_lines(vec![
            "mod s0001_a0;".to_string(),
            "mod s0001_a;".to_string(),
            "mod s0001_a_b;".to_string(),
        ]);
        assert_eq!(formatted, "mod s0001_a;\nmod s0001_a0;\nmod s0001_a_b;\n");
    }

    #[test]
    fn test_remove_last_mod_writes_single_newline() {
        let path = temp_mod_file("remove_last", "\nmod p2752_example;\n");
        remove_mod_sorted(&path, "p2752_example");
        assert_eq!(fs::read_to_string(&path).unwrap(), "\n");
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn test_remove_keeps_remaining_sorted() {
        let path = temp_mod_file(
            "remove_keep",
            "mod p2855_b;\nmod p2752_mid;\nmod p0001_a;\n",
        );
        remove_mod_sorted(&path, "p2752_mid");
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "mod p0001_a;\nmod p2855_b;\n"
        );
        fs::remove_file(&path).unwrap();
    }
}
