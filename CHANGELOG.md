# Changelog

All notable changes to CRIA TUI will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### ✨ Added
- **Stage column**: New `Stage` task-list column showing `ready`, `progress`, `review` or `done`, derived from the `in-progress` / `in-review` labels and the done flag
- **Id column**: New `Id` task-list column showing the global task ID

- **Auto-refresh**: `auto_refresh` and `refresh_interval_seconds` now take effect. The current view reloads in the background, but not while a dialog is open
- **Refresh on project switch**: Selecting a project reloads it in the background and clears an active saved filter

### ⚡ Changed
- **Faster refresh**: Refresh runs in the background and loads only the current view: the selected project or saved filter, and done tasks only when they are shown. Pages load in parallel and compressed, comments follow after the tasks
- **Faster start**: The first screen loads open tasks, projects, labels and filters in parallel
- **Task details**: Comments are shown below the task details
- **Column widths**: Columns with `max_width` only grow as wide as their content, the remaining space goes to columns without `max_width` (usually the task title)

### 🐛 Fixed
- Subtasks of subtasks are no longer missing from the task list. Every nesting level is shown, indented below its parent
- Editing or adding a task keeps the project selection, and a failed reload no longer empties the list
- Saved filters with more than one page of tasks load completely
- Creating a subtask reloads the list instead of showing "Refreshing..." forever

## [1.2.0] - 2025-07-31

### 🔧 Technical Improvements
- **Version Bump**: Updated version to 1.2.0 across all configuration files
- **Code Quality**: Fixed compilation warnings for unused variables and imports
- **Build System**: Updated Cargo.toml, flake.nix, and main.rs version references

This minor release focuses on code quality improvements and ensures clean compilation without warnings.

## [0.8.2] - 2025-07-01

### 🐛 Bug Fixes
- **Test Fixes**: Fixed failing test `test_colorize_input_with_labels` with correct string length assertion
- **Modal Behavior**: Improved modal interaction - opening one modal now automatically closes others
- **Code Quality**: Fixed test assertions and ensured all unit and integration tests pass

### 🔧 Technical Improvements
- **Modal State Management**: Enhanced modal state handling for better user experience
- **Test Reliability**: All tests now pass consistently across different environments

## [0.8.1] - 2025-07-01

### 🔧 Technical Improvements
- **Added Cargo.lock**: Included `Cargo.lock` file for reproducible builds and Nix package support
- **Fixed .gitignore**: Removed `Cargo.lock` from gitignore to ensure it's tracked for applications

This patch release ensures that Nix builds and other package managers can create reproducible builds by having access to the exact dependency versions used during development.

## [0.8.0] - 2025-07-01

### 🎉 Major Release - Production Ready Beta

This is the first major release of CRIA TUI, featuring a complete refactor and comprehensive feature set for task management with Vikunja.

### ✨ Features

#### Core Functionality
- **Complete TUI task management** - Create, edit, delete, and complete tasks
- **Project management** - Switch between projects, create new projects
- **Filter management** - Apply and manage custom filters
- **Auto-suggestion system** - Intelligent suggestions for labels, projects, and assignees
- **Square bracket parsing** - Support for `[label]`, `@[project]`, and `+[assignee]` syntax

#### Enhanced User Experience
- **Multi-word auto-suggestions** - Support for complex label and project names
- **Fuzzy matching** - Smart matching with scoring for better suggestions
- **Visual feedback** - Clear UI states and interactive elements
- **Keyboard-driven workflow** - Complete mouse-free operation

#### Technical Excellence
- **Modular architecture** - Clean separation of UI, state, and API components
- **Comprehensive test coverage** - Tests for modals, pickers, and parsing logic
- **Zero compiler warnings** - Production-ready, clean codebase
- **Performance optimized** - Efficient rendering and state management

### 🔧 Technical Improvements

#### Architecture Refactoring
- Split monolithic files into focused modules:
  - `tui/ui/` - UI rendering components
  - `tui/app/` - Application state and domain logic
  - `tui/modals/` - Modal event handlers
  - `tui/pickers/` - Picker event handlers
  - `vikunja_client/` - API client by resource type

#### Code Quality
- **Event handling refactor** - Dedicated handlers for each modal and picker type
- **Utility centralization** - Common functions in `tui/utils.rs`
- **Error handling** - Robust error handling throughout the application
- **Memory safety** - Leveraging Rust's ownership system for reliability

### 🐛 Bug Fixes
- **Task completion sync** - Fixed "d" key bug where task completion only updated UI
- **Key binding conflicts** - Resolved star '*' vs sort 's' key conflicts
- **Visual rendering issues** - Fixed suggestion insertion bugs in add/edit modal
- **Parser edge cases** - Improved handling of various delimiter styles

### 📚 Documentation
- **Auto-suggestion guide** - Comprehensive `AUTO_SUGGESTION_DEMO.md`
- **Quick-add documentation** - Updated `README-QUICKADD.md` with examples
- **Development roadmap** - Detailed `ROADMAP.md` for future planning
- **Architecture docs** - Clear module organization and responsibilities

### 🧪 Testing
- **Modal event testing** - Comprehensive tests for modal interactions
- **Picker event testing** - Complete picker behavior validation
- **Parser testing** - Edge case coverage for square bracket parsing
- **Integration tests** - API operation validation

### 🔄 Breaking Changes
- **File structure** - Significant reorganization of source files
- **Event handling** - New event handler architecture (internal change)

### 🎯 What's Next (v0.9.0)
- Undo/Redo system
- Global task search
- Configuration system (themes, keybindings)
- Enhanced visual feedback

---

## Version History

### [0.8.1] - 2025-07-01
- Patch release to include Cargo.lock for reproducible builds
- Fixed .gitignore to track Cargo.lock for applications

### [0.8.0] - 2025-07-01
- Initial major release
- Complete TUI task management functionality
- Auto-suggestion system with multi-word support
- Clean, modular architecture
- Comprehensive test coverage
- Zero compiler warnings

---

*For detailed development history and future plans, see [ROADMAP.md](ROADMAP.md)*
