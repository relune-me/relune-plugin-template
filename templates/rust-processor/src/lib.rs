//! Processor template: UTF-8 plain text in, a semantic paragraph snapshot out.
//!
//! The plugin is compiled to a Wasm Component for the contract world
//! `relune:client-plugin/processor@1.1.0` and only ever talks to the host through
//! the SDK's Guest API — never directly to files, network, or system time.

use std::collections::BTreeSet;

use relune_plugin_sdk::guest::{
    self, Content, Guest, LogLevel, ProcessRequest, ProcessResponse, ProcessorError, Session,
    blocks,
    blocks::{FlowBlock, FlowContent, Inline},
    blocks_response, fingerprint_hash, utf8_content_text,
};

/// Change this together with the package name in Cargo.toml and the plugin id.
const FINGERPRINT_LABEL: &[u8] = b"my-processor/0.1.0-snapshot-v3";

/// Bound on how much text the plugin reads from the host per call.
const MAX_TEXT_BYTES: u64 = 1024 * 1024;

struct ParagraphProcessor;

guest::export!(ParagraphProcessor);

impl Guest for ParagraphProcessor {
    /// Configuration-independent semantic fingerprint. Must be stable across
    /// restarts; change it only when behavior changes in a user-visible way.
    fn implementation_fingerprint() -> Result<u64, ProcessorError> {
        Ok(fingerprint_hash(FINGERPRINT_LABEL))
    }

    fn process(
        host: &Session,
        content: Option<&Content>,
        _request: ProcessRequest,
    ) -> Result<ProcessResponse, ProcessorError> {
        host.log(LogLevel::Debug, "paragraph-processor invoked");
        let Some(content) = content else {
            return Err(ProcessorError::InvalidInput);
        };
        let text = utf8_content_text(content, MAX_TEXT_BYTES)?;
        if text.trim().is_empty() {
            return Err(ProcessorError::InvalidInput);
        }
        let paragraphs = paragraph_texts(&text);
        host.log(
            LogLevel::Info,
            &format!(
                "paragraph-processor produced {} paragraph(s)",
                paragraphs.len()
            ),
        );
        Ok(blocks_response(
            paragraph_blocks_json(&paragraphs)?,
            Some("UTF-8".to_owned()),
        ))
    }
}

/// Split on blank-line runs; each non-empty chunk becomes one paragraph.
fn paragraph_texts(text: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !lines.is_empty() {
                paragraphs.push(lines.join("\n").trim().to_owned());
                lines.clear();
            }
        } else {
            lines.push(line);
        }
    }
    if !lines.is_empty() {
        paragraphs.push(lines.join("\n").trim().to_owned());
    }
    paragraphs.into_iter().filter(|p| !p.is_empty()).collect()
}

/// Encode the SDK's semantic snapshot (`"schemaVersion":3`) with one paragraph
/// block per paragraph. The SDK validates keys and text and owns the wire format;
/// this plugin only supplies typed blocks.
fn paragraph_blocks_json(paragraphs: &[String]) -> Result<String, ProcessorError> {
    let blocks: Vec<FlowBlock> = paragraphs
        .iter()
        .enumerate()
        .map(|(index, paragraph)| {
            FlowBlock::new(
                format!("p{index}"),
                FlowContent::Paragraph {
                    inlines: vec![Inline::Text {
                        text: paragraph.clone(),
                        marks: BTreeSet::new(),
                    }],
                },
            )
        })
        .collect();
    blocks::snapshot_json(&blocks).map_err(|_| ProcessorError::InvalidOutput)
}
