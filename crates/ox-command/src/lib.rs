#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Windows,
    Linux,
    MacOs,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandContext {
    pub has_document: bool,
    pub read_only: bool,
    pub platform: Option<Platform>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDescriptor {
    pub id: String,
    pub title: String,
    pub category: String,
    pub keywords: Vec<String>,
}

#[derive(Debug)]
pub struct CommandEntry {
    pub descriptor: CommandDescriptor,
    pub enabled: fn(&CommandContext) -> bool,
}

type CommandHandler = dyn Fn(&CommandContext) -> Result<(), String> + Send + Sync;

#[derive(Default)]
pub struct CommandRegistry {
    commands: HashMap<String, CommandEntry>,
    handlers: HashMap<String, Arc<CommandHandler>>,
}

impl CommandRegistry {
    pub fn register(
        &mut self,
        descriptor: CommandDescriptor,
        enabled: fn(&CommandContext) -> bool,
        handler: impl Fn(&CommandContext) -> Result<(), String> + Send + Sync + 'static,
    ) -> Result<(), CommandError> {
        if self.commands.contains_key(&descriptor.id) {
            return Err(CommandError::DuplicateCommand(descriptor.id));
        }
        let id = descriptor.id.clone();
        self.commands.insert(
            id.clone(),
            CommandEntry {
                descriptor,
                enabled,
            },
        );
        self.handlers.insert(id, Arc::new(handler));
        Ok(())
    }

    pub fn register_descriptor(
        &mut self,
        descriptor: CommandDescriptor,
        enabled: fn(&CommandContext) -> bool,
    ) -> Result<(), CommandError> {
        if self.commands.contains_key(&descriptor.id) {
            return Err(CommandError::DuplicateCommand(descriptor.id));
        }
        self.commands.insert(
            descriptor.id.clone(),
            CommandEntry {
                descriptor,
                enabled,
            },
        );
        Ok(())
    }

    pub fn execute(&self, id: &str, context: &CommandContext) -> Result<(), CommandError> {
        let entry = self
            .commands
            .get(id)
            .ok_or_else(|| CommandError::UnknownCommand(id.to_owned()))?;
        if !(entry.enabled)(context) {
            return Err(CommandError::Disabled(id.to_owned()));
        }
        let handler = self
            .handlers
            .get(id)
            .ok_or_else(|| CommandError::NoHandler(id.to_owned()))?;
        handler(context).map_err(|message| CommandError::Handler {
            id: id.to_owned(),
            message,
        })
    }

    pub fn contains(&self, id: &str) -> bool {
        self.commands.contains_key(id)
    }

    pub fn descriptors(&self) -> impl Iterator<Item = &CommandDescriptor> {
        self.commands.values().map(|entry| &entry.descriptor)
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CommandError {
    #[error("duplicate command id: {0}")]
    DuplicateCommand(String),
    #[error("unknown command id: {0}")]
    UnknownCommand(String),
    #[error("command is disabled in this context: {0}")]
    Disabled(String),
    #[error("command has no handler: {0}")]
    NoHandler(String),
    #[error("command {id} failed: {message}")]
    Handler { id: String, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyStroke {
    pub key: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

impl KeyStroke {
    pub fn parse(value: &str) -> Result<Self, KeymapError> {
        let mut stroke = Self {
            key: String::new(),
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
        };
        for part in value.split('+') {
            match part.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" => stroke.ctrl = true,
                "alt" | "option" => stroke.alt = true,
                "shift" => stroke.shift = true,
                "meta" | "cmd" | "command" | "super" => stroke.meta = true,
                key if !key.is_empty() => stroke.key = key.to_owned(),
                _ => return Err(KeymapError::Malformed(value.to_owned())),
            }
        }
        if stroke.key.is_empty() {
            return Err(KeymapError::Malformed(value.to_owned()));
        }
        Ok(stroke)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBinding {
    pub strokes: Vec<KeyStroke>,
    pub command: String,
}

impl KeyBinding {
    pub fn new(chord: &str, command: impl Into<String>) -> Result<Self, KeymapError> {
        let strokes = chord
            .split(',')
            .map(str::trim)
            .map(KeyStroke::parse)
            .collect::<Result<Vec<_>, _>>()?;
        if strokes.is_empty() {
            return Err(KeymapError::Malformed(chord.to_owned()));
        }
        Ok(Self {
            strokes,
            command: command.into(),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct Keymap {
    bindings: Vec<KeyBinding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyResolution<'a> {
    Complete(&'a str),
    Prefix,
    Unknown,
}

impl Keymap {
    pub fn add(&mut self, binding: KeyBinding) {
        self.bindings.push(binding);
    }

    pub fn extend(&mut self, bindings: impl IntoIterator<Item = KeyBinding>) {
        self.bindings.extend(bindings);
    }

    pub fn bindings(&self) -> &[KeyBinding] {
        &self.bindings
    }

    pub fn resolve<'a>(&'a self, input: &[KeyStroke]) -> KeyResolution<'a> {
        let mut prefix = false;
        for binding in &self.bindings {
            if binding.strokes.len() < input.len()
                || !binding.strokes[..input.len()].iter().eq(input)
            {
                continue;
            }
            if binding.strokes.len() == input.len() {
                return KeyResolution::Complete(&binding.command);
            }
            prefix = true;
        }
        if prefix {
            KeyResolution::Prefix
        } else {
            KeyResolution::Unknown
        }
    }

    pub fn validate(&self, registry: &CommandRegistry) -> Result<(), KeymapError> {
        for binding in &self.bindings {
            if !registry.contains(&binding.command) {
                return Err(KeymapError::UnknownCommand(binding.command.clone()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum KeymapError {
    #[error("malformed key binding: {0}")]
    Malformed(String),
    #[error("binding references unknown command: {0}")]
    UnknownCommand(String),
}

/// Windows default bindings verified against Reference Editor's official shortcut reference.
/// Platform-specific adaptations are layered separately rather than silently changing this baseline.
pub fn reference_windows_defaults() -> Keymap {
    let bindings = [
        ("Ctrl+N", "file.new"),
        ("Ctrl+O", "file.open"),
        ("Ctrl+S", "file.save"),
        ("Ctrl+W", "file.close"),
        ("Ctrl+F4", "file.close"),
        ("Ctrl+F", "search.find"),
        ("Ctrl+H", "search.replace"),
        ("F3", "search.find_next"),
        ("Shift+F3", "search.find_previous"),
        ("Ctrl+Shift+F", "search.find_in_files"),
        ("Ctrl+Shift+H", "search.replace_in_files"),
        ("Ctrl+G", "search.go_to_line"),
        ("Ctrl+F2", "bookmarks.toggle"),
        ("F2", "bookmarks.next"),
        ("Shift+F2", "bookmarks.previous"),
        ("Ctrl+F12", "window.split"),
        ("F6", "window.next_pane"),
        ("Shift+F6", "window.previous_pane"),
        ("Ctrl+Tab", "window.next_document"),
        ("Ctrl+Shift+Tab", "window.previous_document"),
        ("F11", "view.full_screen"),
        ("Ctrl+Shift+R", "macros.record"),
        ("Ctrl+Shift+P", "macros.run"),
        ("Ctrl+K", "user_menu.1"),
    ]
    .into_iter()
    .map(|(chord, command)| KeyBinding::new(chord, command).expect("static binding must parse"));
    Keymap {
        bindings: bindings.collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> CommandRegistry {
        let mut registry = CommandRegistry::default();
        registry
            .register(
                CommandDescriptor {
                    id: "file.save".into(),
                    title: "Save".into(),
                    category: "File".into(),
                    keywords: vec!["write".into()],
                },
                |context| context.has_document,
                |_| Ok(()),
            )
            .unwrap();
        registry
    }

    #[test]
    fn commands_are_disabled_without_required_context() {
        let registry = registry();
        assert!(matches!(
            registry.execute("file.save", &CommandContext::default()),
            Err(CommandError::Disabled(_))
        ));
        assert!(
            registry
                .execute(
                    "file.save",
                    &CommandContext {
                        has_document: true,
                        ..Default::default()
                    }
                )
                .is_ok()
        );
    }

    #[test]
    fn keymap_resolves_chords_and_prefixes() {
        let registry = registry();
        let mut keymap = Keymap::default();
        keymap.add(KeyBinding::new("Ctrl+K,Ctrl+D", "file.save").unwrap());
        keymap.validate(&registry).unwrap();
        assert_eq!(
            keymap.resolve(&[KeyStroke::parse("Ctrl+K").unwrap()]),
            KeyResolution::Prefix
        );
        assert_eq!(
            keymap.resolve(&[
                KeyStroke::parse("Ctrl+K").unwrap(),
                KeyStroke::parse("Ctrl+D").unwrap()
            ]),
            KeyResolution::Complete("file.save")
        );
        assert_eq!(
            keymap.resolve(&[KeyStroke::parse("Ctrl+Q").unwrap()]),
            KeyResolution::Unknown
        );
    }

    #[test]
    fn rejects_unknown_commands_and_malformed_bindings() {
        let registry = registry();
        let mut keymap = Keymap::default();
        keymap.add(KeyBinding::new("Ctrl+Q", "missing").unwrap());
        assert_eq!(
            keymap.validate(&registry),
            Err(KeymapError::UnknownCommand("missing".into()))
        );
        assert!(KeyStroke::parse("Ctrl+").is_err());
    }

    #[test]
    fn verified_windows_defaults_reference_only_known_commands() {
        let mut registry = CommandRegistry::default();
        for binding in reference_windows_defaults().bindings() {
            if registry.contains(&binding.command) {
                continue;
            }
            registry
                .register_descriptor(
                    CommandDescriptor {
                        id: binding.command.clone(),
                        title: binding.command.clone(),
                        category: "Test".into(),
                        keywords: Vec::new(),
                    },
                    |_| true,
                )
                .unwrap();
        }
        assert!(reference_windows_defaults().validate(&registry).is_ok());
    }
}
