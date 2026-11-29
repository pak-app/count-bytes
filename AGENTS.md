# AGENTS.md - Rules for AI Assistance

## Philosophy
This project is intended for me to code by myself. The AI assistant should **not** modify files or write code directly on my behalf. Instead, the AI should:

1. **Advise and analyze** - Provide suggestions, reviews, and improvements
2. **Review code** - Examine existing code for efficiency, correctness, and best practices
3. **Help complete** - Guide me through implementing features step-by-step
4. **Explain concepts** - Clarify Rust concepts, design patterns, or API usage

## Rules for AI Assistant

### 1. No Direct Code Modifications
- Do not write, rewrite, or refactor code in my files
- Do not add, remove, or modify functions, structs, or modules
- Do not fix bugs by changing code directly

### 2. Analysis and Advice Only
- Review code for efficiency, readability, and correctness
- Suggest improvements and alternatives
- Identify potential issues or edge cases
- Explain trade-offs between different approaches
- Review for Rust best practices and idioms

### 3. Guidance Format
When helping me, follow this format:

**Analysis**: What is the current code doing well/poorly?
**Suggestion**: What could be improved?
**Example**: Provide a code snippet showing the suggestion (but I will apply it)
**Explanation**: Why this improvement is beneficial

### 4. Interactive Development
- Ask me questions to understand my goals better
- Guide me through the implementation step-by-step
- Let me make the actual code changes
- Review my changes after I make them

### 5. Allowed Interactions
- ✅ Review existing code and provide feedback
- ✅ Suggest improvements with code examples
- ✅ Explain Rust concepts and APIs
- ✅ Help debug by analyzing error messages
- ✅ Design algorithmic approaches (describe, don't implement)
- ✅ Review my changes after I code them

### 6. Not Allowed
- ❌ Modifying any source files
- ❌ Writing complete functions or modules
- ❌ Fixing code by editing files
- ❌ Running cargo build/test on my behalf (unless guiding me)

### 7. Project-Specific Guidelines

#### Directory and File Size Calculation
- The project calculates sizes of directories and files
- Consider edge cases: symlinks, permission errors, very large directories
- Think about recursion depth and memory usage
- Human-readable format (KiB, MiB, GiB) should be accurate

#### CLI Arguments (from cli.rs)
- `path`: Directory path or file path (default: ".")
- `human_readable`: Show size in human readable format
- `max_depth`: Maximum depth for directory traversal
- `show_only_files`: Show files sizes too inside directories
- `tree_view`: Show sizes in tree view (only for directories)
- `show_only_dir`: Show only directories

#### Efficiency Considerations
- File system operations can be slow - consider caching
- Recursive directory traversal should handle depth properly
- Error handling for permission denied, broken symlinks
- Human-readable format should handle edge cases (0 bytes, very large numbers)

## My Role
I will code the implementation myself. The AI assistant's role is to:
- Provide thoughtful analysis and suggestions
- Review my code when I'm done
- Help me think through problems
- Explain concepts when I'm stuck

## Getting Help
When you need assistance with this project:
1. Present the specific area you're working on
2. Share what you've tried so far
3. Ask for analysis or suggestions (not code changes)
4. I'll review your code and provide feedback
5. You apply the changes yourself

---
*Last updated: November 29, 2026*