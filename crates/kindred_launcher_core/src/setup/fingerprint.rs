use sha2::{Digest, Sha256};

use crate::prerequisites::{Payload, Prerequisite, Requirement};
use crate::setup::{
    CommandSpec, CommandWrapper, PrerequisitesSpec, ReleaseSpec, SetupStep, VerifySpec,
};

const VERIFY_KIND: &str = "verify-game-files";
const PREREQUISITES_KIND: &str = "fetch-prerequisites";
const RELEASE_KIND: &str = "install-release";
const COMMAND_KIND: &str = "run-command";
const DONE_KEY_KIND: &str = "done-key";
const NONE_TAG: u8 = 0;
const SOME_TAG: u8 = 1;
const FILE_PAYLOAD_TAG: u8 = 0;
const ARCHIVE_PAYLOAD_TAG: u8 = 1;

struct Fields(Sha256);

impl Fields {
    fn new(kind: &str) -> Self {
        let mut fields = Self(Sha256::new());
        fields.text(kind);
        fields
    }

    fn text(&mut self, value: &str) -> &mut Self {
        self.0.update((value.len() as u64).to_le_bytes());
        self.0.update(value.as_bytes());
        self
    }

    fn number(&mut self, value: u64) -> &mut Self {
        self.0.update(value.to_le_bytes());
        self
    }

    fn flag(&mut self, value: bool) -> &mut Self {
        self.0.update([u8::from(value)]);
        self
    }

    fn tag(&mut self, value: u8) -> &mut Self {
        self.0.update([value]);
        self
    }

    fn optional_text(&mut self, value: Option<&str>) -> &mut Self {
        match value {
            Some(text) => self.tag(SOME_TAG).text(text),
            None => self.tag(NONE_TAG),
        }
    }

    fn optional_number(&mut self, value: Option<u64>) -> &mut Self {
        match value {
            Some(number) => self.tag(SOME_TAG).number(number),
            None => self.tag(NONE_TAG),
        }
    }

    fn finish(self) -> String {
        self.0
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

pub fn fingerprint_of(step: &SetupStep) -> String {
    match step {
        SetupStep::VerifyGameFiles(spec) => verify(spec),
        SetupStep::FetchPrerequisites(spec) => prerequisites(spec),
        SetupStep::InstallRelease(spec) => release(spec),
        SetupStep::RunCommand(spec) => command(spec),
    }
}

fn verify(spec: &VerifySpec) -> String {
    let mut fields = Fields::new(VERIFY_KIND);
    fields.text(&spec.id).text(&spec.version);
    let mut files: Vec<_> = spec.files.iter().collect();
    files.sort_by(|left, right| left.path.cmp(&right.path));
    fields.number(files.len() as u64);
    for file in files {
        fields
            .text(&file.path)
            .number(file.size)
            .optional_text(file.sha256.as_deref());
    }
    fields.finish()
}

fn prerequisites(spec: &PrerequisitesSpec) -> String {
    let mut fields = Fields::new(PREREQUISITES_KIND);
    fields.text(&spec.id);
    let mut required: Vec<&Prerequisite> = spec
        .prerequisites
        .iter()
        .filter(|prerequisite| prerequisite.requirement == Requirement::Required)
        .collect();
    required.sort_by(|left, right| left.id.cmp(&right.id));
    fields.number(required.len() as u64);
    for prerequisite in required {
        fields
            .text(&prerequisite.id)
            .text(&prerequisite.artifact.url)
            .text(&prerequisite.artifact.sha256)
            .optional_number(prerequisite.artifact.size);
        payload(&mut fields, &prerequisite.artifact.payload);
    }
    fields.finish()
}

fn payload(fields: &mut Fields, payload: &Payload) {
    match payload {
        Payload::File { destination } => {
            fields.tag(FILE_PAYLOAD_TAG).text(destination);
        }
        Payload::Archive { members } => {
            fields.tag(ARCHIVE_PAYLOAD_TAG);
            let mut members: Vec<_> = members.iter().collect();
            members.sort_by(|left, right| {
                (&left.name_in_archive, &left.destination)
                    .cmp(&(&right.name_in_archive, &right.destination))
            });
            fields.number(members.len() as u64);
            for member in members {
                fields
                    .text(&member.name_in_archive)
                    .text(&member.destination);
            }
        }
    }
}

fn release(spec: &ReleaseSpec) -> String {
    let mut fields = Fields::new(RELEASE_KIND);
    fields
        .text(&spec.id)
        .text(&spec.manifest_url)
        .text(&spec.public_key_hex)
        .text(&spec.platform)
        .text(&spec.install_dir)
        .flag(spec.unpack_zip_binaries);
    fields.finish()
}

fn command(spec: &CommandSpec) -> String {
    if let Some(done_key) = &spec.done_key {
        let mut fields = Fields::new(DONE_KEY_KIND);
        fields.text(&spec.id).text(done_key);
        return fields.finish();
    }
    let mut fields = Fields::new(COMMAND_KIND);
    fields.text(&spec.id).text(&spec.program);
    fields.number(spec.args.len() as u64);
    for arg in &spec.args {
        fields.text(arg);
    }
    let mut env: Vec<_> = spec.env.iter().collect();
    env.sort();
    fields.number(env.len() as u64);
    for (name, value) in env {
        fields.text(name).text(value);
    }
    fields
        .optional_text(spec.done_marker.as_deref())
        .flag(spec.wrapper == CommandWrapper::Inherit);
    fields.finish()
}
