use observatory_domain::ProjectSnapshot;

#[derive(Debug, Clone, Default)]
pub(super) struct RepositoryFacts {
    pub has_sbom: bool,
    pub has_attestation: bool,
    pub has_lockfile: bool,
}

impl RepositoryFacts {
    pub fn collect(snapshot: &ProjectSnapshot) -> Self {
        let mut facts = Self::default();
        for entry in &snapshot.project_entries {
            let name = entry.relative_path.to_string_lossy().to_ascii_lowercase();
            facts.has_sbom |= name.ends_with("sbom.json")
                || name.ends_with("sbom.spdx")
                || name.ends_with("bom.json")
                || name.ends_with("cyclonedx.json");
            facts.has_attestation |= name.contains("attestation")
                || name.ends_with(".intoto.jsonl")
                || name.contains("provenance");
            facts.has_lockfile |= name.ends_with("cargo.lock")
                || name.ends_with("package-lock.json")
                || name.ends_with("pnpm-lock.yaml")
                || name.ends_with("poetry.lock")
                || name.ends_with("go.sum");
        }
        facts
    }
}
