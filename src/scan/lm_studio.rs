//! # LM Studio's models folder
//!
//! LM Studio keeps models as `<models folder>/<publisher>/<model>/<file>.gguf`, three levels down; the folder is
//! found by `locations` (specs/stores/lm-studio.md LMS-001 and LMS-002).
//!
//! Spec: specs/stores/lm-studio.md LMS-003 (IMPL, the layout) and LMS-004 (SHOULD, SUG-042): GGUF files exactly three
//! levels down are listed, as `<publisher>/<model>/<file>`, without taking `<publisher>/<model>` to be a Hugging
//! Face repository. LMS-004 says LM Studio treats a file whose `general.type` is not `model` (a projector) as a side
//! file of the model folder; telling that needs the file read, which tenstag leaves to the programs that read models
//! (specs/listing.md LST-024), so a projector is listed like any GGUF file, kept together with the folder's other
//! files (LST-026). Nothing else is listed.

use std::path::Path;

use super::{Entry, gguf_entry, relative};

/// The GGUF models three levels below the models folder `root`.
pub(super) fn scan(root: &Path, found: &mut Vec<Entry>) {
    let dirs = |dir: &Path| -> Vec<std::path::PathBuf> {
        let mut out: Vec<_> =
            std::fs::read_dir(dir).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).collect()).unwrap_or_default();
        out.sort();
        out
    };
    for publisher in dirs(root).into_iter().filter(|p| p.is_dir()) {
        for model in dirs(&publisher).into_iter().filter(|p| p.is_dir()) {
            // SPEC tenstag specs/listing.md LST-024 (MUST): a projector is an entry too; LST-026: a model folder's
            // GGUF entries are kept together.
            for file in dirs(&model).into_iter().filter(|p| p.is_file()) {
                let id = relative(root, &file).trim_end_matches(".gguf").to_string();
                if let Some(mut entry) = gguf_entry(id, &file) {
                    entry.groups = vec![format!("folder:{}", model.display())];
                    found.push(entry);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::locations::Kind;
    use crate::scan::scan;
    use crate::scan::tests::{location, write};
    use crate::test_dir;

    #[test]
    fn models_are_three_levels_down_and_a_projector_is_listed_with_its_folder() {
        let root = test_dir("lm-studio");
        write(&root.join("lmstudio-community/Qwen3-0.6B-GGUF/Qwen3-0.6B-Q8_0.gguf"), b"12");
        write(&root.join("lmstudio-community/Qwen3-0.6B-GGUF/mmproj-Qwen3-0.6B-F16.gguf"), b"1");
        write(&root.join("lmstudio-community/Qwen3-0.6B-GGUF/MMPROJ-Qwen3-Q8_0.gguf"), b"1");
        write(&root.join("loose-Q8_0.gguf"), b"1");
        write(&root.join("a/b/c/deep-Q8_0.gguf"), b"1");
        let entries = scan(&[location(&root, Kind::LmStudio)]);
        let ids: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
        let p = "lmstudio-community/Qwen3-0.6B-GGUF";
        let (big, model, small) =
            (format!("{p}/MMPROJ-Qwen3-Q8_0"), format!("{p}/Qwen3-0.6B-Q8_0"), format!("{p}/mmproj-Qwen3-0.6B-F16"));
        assert_eq!(ids, [&big, &model, &small], "a name does not say what a file is (LST-024)");
        assert_eq!(entries[1].stored_with, [big, small]);
        assert!(entries.iter().all(|e| e.role.is_none()), "LM Studio keeps no record of what a file is for");
    }
}
