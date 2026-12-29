//! The data the window draws. For now it comes from a small demo mailbox;
//! later the same shapes are filled from IMAP.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    Inbox,
    Starred,
    Sent,
    Drafts,
    Trash,
}

impl Folder {
    pub const ALL: [Folder; 5] = [
        Folder::Inbox,
        Folder::Starred,
        Folder::Sent,
        Folder::Drafts,
        Folder::Trash,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Folder::Inbox => "Inbox",
            Folder::Starred => "Starred",
            Folder::Sent => "Sent",
            Folder::Drafts => "Drafts",
            Folder::Trash => "Trash",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Folder::Inbox => "Inbox",
            Folder::Starred => "Starred",
            Folder::Sent => "Sent",
            Folder::Drafts => "Drafts",
            Folder::Trash => "Trash",
        }
    }
}

#[derive(Clone)]
pub struct Message {
    pub folder: Folder,
    pub sender: String,
    pub email: String,
    pub subject: String,
    pub preview: String,
    pub body: String,
    pub time: String,
    pub unread: bool,
    pub starred: bool,
}

impl Message {
    pub fn initial(&self) -> String {
        self.sender
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string())
    }
}

pub fn demo_mailbox() -> Vec<Message> {
    vec![
        Message {
            folder: Folder::Inbox,
            sender: "GitHub".into(),
            email: "noreply@github.com".into(),
            subject: "[auxdev2/renpy-desktop] Your first release is waiting".into(),
            preview: "Tag a version and publish a release so people can download the tool.".into(),
            body: "Hi auxdev2,\n\nYour repository renpy-desktop now has everything people look for except a release. Tagging v0.1.0 takes one command:\n\n    git tag v0.1.0 && git push --tags\n\nThen publish it from the Releases page and the download link appears on the repository home page.\n\n— GitHub".into(),
            time: "9:41 AM".into(),
            unread: true,
            starred: true,
        },
        Message {
            folder: Folder::Inbox,
            sender: "Arch Linux".into(),
            email: "arch-announce@lists.archlinux.org".into(),
            subject: "virtualbox-host-modules rebuild for linux 6.12".into(),
            preview: "The kernel modules were rebuilt against the latest kernel and are in extra.".into(),
            body: "The virtualbox-host-modules-arch package has been rebuilt for linux 6.12.9.\n\nIf you keep the official kernel you can simply update; if you run a custom kernel, use virtualbox-host-dkms instead so the modules are built on your machine.\n\nAfter updating, load the module again:\n\n    sudo modprobe vboxdrv\n\nArch Linux package maintainers".into(),
            time: "8:15 AM".into(),
            unread: true,
            starred: false,
        },
        Message {
            folder: Folder::Inbox,
            sender: "Amina".into(),
            email: "amina@example.com".into(),
            subject: "les suites arithmétiques, exercice 3".into(),
            preview: "J'ai refait l'exercice avec ta méthode et je trouve r = 5/3, c'est bon ?".into(),
            body: "Salut,\n\nJ'ai refait l'exercice 3 avec ta méthode : on part de U3 et on ajoute (n - 3) fois la raison.\n\nJe trouve r = 5/3 et Un = 5n/3, et pour la somme S = 195.\n\nC'est bon ou j'ai sauté une étape ?\n\nAmina".into(),
            time: "Yesterday".into(),
            unread: false,
            starred: false,
        },
        Message {
            folder: Folder::Inbox,
            sender: "Crates.io".into(),
            email: "noreply@crates.io".into(),
            subject: "eframe 0.38.1 published".into(),
            preview: "A new version of eframe is available: bug fixes for Wayland scaling.".into(),
            body: "eframe 0.38.1 is out.\n\nHighlights:\n  - fixed fractional scaling on Wayland when the compositor reports a non-integer scale\n  - text input no longer loses focus after a window resize\n  - smaller binary size for the glow backend\n\nUpdate with:\n\n    cargo update -p eframe\n\nThe crates.io team".into(),
            time: "Yesterday".into(),
            unread: false,
            starred: false,
        },
        Message {
            folder: Folder::Inbox,
            sender: "Youssef".into(),
            email: "me@example.com".into(),
            subject: "notes pour le devoir du 7 janvier".into(),
            preview: "Réviser : limites, dérivées, suites. Faire les exercices du chapitre 4.".into(),
            body: "À réviser avant le 7 janvier :\n\n1. Limites et continuité\n2. Dérivation, tableau de variation\n3. Suites arithmétiques et géométriques\n4. Les exercices du chapitre 4 (les deux derniers sont les plus proches du contrôle)\n\nPrévoir deux séances de deux heures.".into(),
            time: "Dec 27".into(),
            unread: false,
            starred: true,
        },
        Message {
            folder: Folder::Inbox,
            sender: "GitHub".into(),
            email: "noreply@github.com".into(),
            subject: "[auxdev2/repo-check] Workflow run failed".into(),
            preview: "tests: 1 job failed on python 3.9.".into(),
            body: "The workflow tests failed on the branch main.\n\nJob: test (3.9)\nStep: Run the test suite\n\n    TypeError: 'type' object is not subscriptable\n\nThe failure comes from using the PEP 604 union syntax on a Python version older than 3.10.\n\nView the run for the full log.\n\n— GitHub Actions".into(),
            time: "Dec 26".into(),
            unread: false,
            starred: false,
        },
        Message {
            folder: Folder::Sent,
            sender: "Me".into(),
            email: "me@example.com".into(),
            subject: "Re: les suites arithmétiques, exercice 3".into(),
            preview: "Oui c'est juste. Pense juste à vérifier avec U3 et U12.".into(),
            body: "Salut Amina,\n\nOui c'est juste. Pense juste à vérifier à la fin : U3 doit donner 5 et U12 doit donner 20, sinon il y a une erreur quelque part.\n\nPour la somme, le nombre de termes de U3 à U15 est bien 13, pas 12 : c'est l'erreur classique.\n\nBon courage !".into(),
            time: "Yesterday".into(),
            unread: false,
            starred: false,
        },
        Message {
            folder: Folder::Drafts,
            sender: "Draft".into(),
            email: "me@example.com".into(),
            subject: "idée : mailgui".into(),
            preview: "Un client mail en Rust : IMAP, threads, recherche locale.".into(),
            body: "Un client mail natif en Rust.\n\n- IMAP pour lire, SMTP pour envoyer\n- les messages groupés par thread comme dans Gmail\n- recherche locale dans ce qui est déjà téléchargé\n- une seule fenêtre, trois colonnes, pas de navigateur".into(),
            time: "Dec 28".into(),
            unread: false,
            starred: false,
        },
    ]
}

/// Which messages the window shows for a folder and a search box.
pub fn filter(messages: &[Message], folder: Folder, query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    messages
        .iter()
        .enumerate()
        .filter(|(_, message)| match folder {
            Folder::Starred => message.starred,
            folder => message.folder == folder,
        })
        .filter(|(_, message)| {
            query.is_empty()
                || message.subject.to_lowercase().contains(&query)
                || message.sender.to_lowercase().contains(&query)
                || message.preview.to_lowercase().contains(&query)
        })
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_folder_has_a_name() {
        for folder in Folder::ALL {
            assert!(!folder.name().is_empty());
        }
    }

    #[test]
    fn the_demo_mailbox_is_not_empty() {
        assert!(demo_mailbox().len() >= 5);
    }

    #[test]
    fn inbox_shows_only_inbox_messages() {
        let messages = demo_mailbox();
        let visible = filter(&messages, Folder::Inbox, "");
        assert!(!visible.is_empty());
        for index in visible {
            assert_eq!(messages[index].folder, Folder::Inbox);
        }
    }

    #[test]
    fn starred_shows_only_starred_messages() {
        let messages = demo_mailbox();
        for index in filter(&messages, Folder::Starred, "") {
            assert!(messages[index].starred);
        }
    }

    #[test]
    fn search_matches_subject_and_sender() {
        let messages = demo_mailbox();
        let by_subject = filter(&messages, Folder::Inbox, "renpy");
        assert!(by_subject.iter().any(|index| messages[*index].subject.to_lowercase().contains("renpy")));

        let by_sender = filter(&messages, Folder::Inbox, "arch");
        assert!(by_sender.iter().any(|index| messages[*index].sender.to_lowercase().contains("arch")));
    }

    #[test]
    fn search_ignores_case_and_spaces() {
        let messages = demo_mailbox();
        assert_eq!(
            filter(&messages, Folder::Inbox, "  RENPY ").len(),
            filter(&messages, Folder::Inbox, "renpy").len()
        );
    }

    #[test]
    fn a_search_with_no_match_returns_nothing() {
        let messages = demo_mailbox();
        assert!(filter(&messages, Folder::Inbox, "zzzzzzzz").is_empty());
    }
}
