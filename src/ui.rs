use colored::Colorize;
use std::{path::PathBuf};

#[derive(Debug, Default)]
pub struct TreeNode {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new_dir(name: String) -> Self {
        Self {
            name,
            size: 0,
            is_dir: true,
            children: Vec::new(),
        }
    }

    pub fn new_file(name: String, size: u64) -> Self {
        Self {
            name,
            size,
            is_dir: false,
            children: Vec::new(),
        }
    }
}

const WHITE_GAP: &str = "    ";
const VERTICAL_LINE: &str = "│   ";
const L_LINE: &str = "└── ";
const LL_LINE: &str = "├── ";

fn make_size_human_readable(size: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];

    let mut value = size as f64;
    let mut index = 0;

    while value >= 1024.0 && index < UNITS.len() - 1 {
        value /= 1024.0;
        index += 1;
    }

    let formatted = if value >= 100.0 || value == value.floor() {
        format!("{:.0} {}", value, UNITS[index])
    } else {
        format!("{:.1} {}", value, UNITS[index])
    };

    formatted
}

pub fn show_single_file_size(path: PathBuf, size: u64, is_human_readable: bool) {
    let default_spacing: usize = 20;
    let spacing: &str = " ";

    if is_human_readable {
        let formatted = make_size_human_readable(size);
        println!(
            "{}{}{}",
            formatted,
            spacing.repeat(default_spacing - formatted.len()),
            path.display()
        );
    } else {
        let formatted: String = format!("{size} B");
        println!(
            "{}{}{}",
            formatted,
            spacing.repeat(default_spacing - formatted.len()),
            path.display()
        );
    }
}

pub fn show_total_size(size: u64, is_human_readable: bool) {
    if is_human_readable {
        let formatted = make_size_human_readable(size);
        println!("Total size is {}", formatted);
    } else {
        println!("Total size is {} bytes", size);
    }
}

pub fn render_tree_view(node: &TreeNode, prefix: &str, branch: &str, depth: usize) {
    render_branch(prefix, branch, &node.name, node.size, node.is_dir);

    let next_prefix = if depth == 0 {
        String::new()
    } else if branch == L_LINE {
        format!("{}{}", prefix, WHITE_GAP)
    } else {
        format!("{}{}", prefix, VERTICAL_LINE)
    };

    let count = node.children.len();
    for (i, c) in node.children.iter().enumerate() {
        let child_branch = if i == count - 1 { L_LINE } else { LL_LINE };

        if c.is_dir {
            render_tree_view(c, &next_prefix, child_branch, depth + 1);
        } else {
            render_branch(&next_prefix, child_branch, &c.name, c.size, c.is_dir);
        }
    }
}

fn render_branch(prefix: &str, branch: &str, name: &str, size: u64, is_dir: bool) {
    let name_display = if is_dir {
        name.blue().bold()
    } else {
        name.green()
    };

    let formatted_size = make_size_human_readable(size);

    let branch_display = branch.cyan();
    let size_display = formatted_size.dimmed();

    println!(
        "{}{}{} {}",
        prefix, branch_display, name_display, size_display
    );
}
