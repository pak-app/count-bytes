use crate::cli::Args;
use crate::files::get_file_size;
use crate::ui::{TreeNode, render_tree_view, show_single_file_size, show_total_size};
use std::fs;
use std::path::PathBuf;

pub fn process(args: Args) {
    let path = args.path;
    let is_human_readable = args.human_readable;
    let max_depth: Option<usize> = args.max_depth;
    let tree_view = args.tree_view;
    let show_files: bool = args.show_files;

    let root_node = calculate_size(
        &path,
        is_human_readable,
        &path,
        max_depth,
        &tree_view,
        &show_files,
    );

    let total_size = root_node.size;

    if tree_view {
        render_tree_view(&root_node, "", "", 0);
    }
    show_total_size(total_size, is_human_readable);
}

fn depth_diff(ancestor: &PathBuf, child: &PathBuf) -> Option<usize> {
    let a: Vec<_> = ancestor.components().collect();
    let c: Vec<_> = child.components().collect();
    if c.starts_with(&a) {
        Some(c.len() - a.len())
    } else {
        None
    }
}

fn calculate_size(
    path: &PathBuf,
    is_human_readable: bool,
    root_path: &PathBuf,
    max_depth: Option<usize>,
    tree_view: &bool,
    show_files: &bool,
) -> TreeNode {
    let mut dir_size: u64 = 0;
    let d_diff = depth_diff(root_path, path);

    let mut root_node: TreeNode = TreeNode::default();

    let root_dir_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| {
            std::env::current_dir()
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
                .unwrap_or_else(|| '.'.to_string())
        });

    let entities = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!(
                "Warning: Could not read directory {}: {}",
                path.display(),
                e
            );
            return TreeNode::new_dir(root_dir_name);
        }
    };

    if max_depth.map_or(false, |max| d_diff > Some(max)) {
        return root_node;
    }

    root_node = TreeNode::new_dir(root_dir_name);

    for entry in entities {
        let entry = entry.unwrap();
        let entry_path = entry.path();

        let metadata = match fs::symlink_metadata(&entry_path) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("Warning: Could not read {}: {}", entry_path.display(), e);
                continue;
            }
        };

        // skip the symlink files
        if metadata.file_type().is_symlink() {
            continue;
        }

        if entry_path.is_dir() {
            let child_node = calculate_size(
                &entry_path,
                is_human_readable,
                root_path,
                max_depth,
                tree_view,
                show_files,
            );

            dir_size += child_node.size;
            root_node.children.push(child_node);
        } else {
            let mut file_size: u64 = 0;
            let file_name = entry_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string();

            match get_file_size(entry_path.clone()) {
                Ok(size) => file_size = size,
                Err(err) => eprintln!("Error occured: {}", err),
            }

            if !*tree_view && *show_files {
                show_single_file_size(entry_path, file_size, is_human_readable);
            }
            root_node
                .children
                .push(TreeNode::new_file(file_name, file_size));

            dir_size += file_size;
        }
    }

    root_node.size = dir_size;

    root_node
}
