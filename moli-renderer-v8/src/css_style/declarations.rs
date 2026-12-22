use crate::webidl;

use cssparser::{
    ParseError, Parser, ParserInput, SourcePosition, ToCss, Token, TokenSerializationType,
};
use moli_css_parse::{
    CssDeclaration, CssFontFace, DeclarationParseOptions, parse_declaration_list, parse_font_faces,
};

pub(crate) use moli_css_parse::{
    camel_case_style_property_name, canonical_style_property_identifier,
    canonical_style_property_name, escape_top_level_semicolons, serialize_style_property_name,
};

/// Filter Stylo's names to the public CSS property surface. Accessor installation
/// and computed declaration enumeration must use the same exposure policy.
pub(crate) fn stylo_property_is_chromium_exposed(name: &str) -> bool {
    !name.starts_with("-moz-")
        && !name.starts_with("-x-")
        && !matches!(name, "mask-position-x" | "mask-position-y")
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CSSStyleDeclaration.item")]
pub(crate) struct CssStyleDeclarationItemArgs {
    #[webidl(
        required,
        missing_message = "Failed to execute 'item' on 'CSSStyleDeclaration'"
    )]
    pub(crate) index: u32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CSSStyleDeclaration.setProperty")]
pub(crate) struct CssStyleDeclarationSetPropertyArgs {
    #[webidl(
        required,
        missing_message = "Failed to execute 'setProperty' on 'CSSStyleDeclaration'"
    )]
    pub(crate) property: String,
    #[webidl(
        required,
        missing_message = "Failed to execute 'setProperty' on 'CSSStyleDeclaration'",
        treat_null_as_empty_string
    )]
    pub(crate) value: String,
    #[webidl(default = "", treat_null_as_empty_string)]
    pub(crate) priority: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CSSStyleDeclaration property")]
pub(crate) struct CssStyleDeclarationPropertyArgs {
    #[webidl(
        required,
        missing_message = "Failed to execute CSS property method on 'CSSStyleDeclaration'"
    )]
    pub(crate) property: String,
}

#[derive(Clone)]
pub(crate) struct CssStyleEntry {
    pub(crate) name: String,
    pub(crate) value: String,
    pub(crate) priority: bool,
}

#[derive(Clone, Default)]
pub(crate) struct CssInlineStyleDeclarationState {
    pub(crate) block: moli_css_parse::CssDeclarationBlock,
    pub(crate) entries: Vec<CssStyleEntry>,
    pub(crate) side_entries: Vec<CssStyleEntry>,
}

impl CssInlineStyleDeclarationState {
    pub(crate) fn entries(&self) -> Vec<CssStyleEntry> {
        if self.entries.iter().any(|entry| entry.name == "all") {
            return self.entries.clone();
        }
        if self.side_entries.is_empty() && self.entries.is_empty() && !self.block.is_empty() {
            return self.pdb_entries();
        }
        if self.entries.is_empty() && !self.block.is_empty() {
            let mut entries = self.pdb_entries();
            entries.extend(self.side_entries.clone());
            return entries;
        }
        if let Some(entries) =
            css_style_entries_with_pdb_block(&self.entries, &self.side_entries, &self.block)
        {
            return entries;
        }
        self.entries.clone()
    }

    /// Returns the winning value for an already-canonicalized longhand without
    /// cloning the declaration list or canonicalizing every stored name.
    ///
    /// This intentionally does not expand shorthands. It is for renderer-only
    /// typed facts whose declarations are stored in the side projection
    /// because the Servo-flavored Stylo build does not expose that longhand.
    pub(crate) fn canonical_longhand_value(&self, property: &str) -> Option<&str> {
        let mut normal = None;
        let mut important = None;
        for entry in &self.entries {
            if entry.name != property {
                continue;
            }
            if entry.priority {
                important = Some(entry.value.as_str());
            } else {
                normal = Some(entry.value.as_str());
            }
        }
        important.or(normal)
    }

    pub(crate) fn property_names(&self) -> Vec<String> {
        if self.side_entries.is_empty() && self.entries.is_empty() && !self.block.is_empty() {
            return stylo_declaration_block_property_names(&self.block);
        }
        self.entries().into_iter().map(|entry| entry.name).collect()
    }

    pub(crate) fn css_text(&self) -> String {
        if self.entries.iter().any(|entry| entry.name == "all") {
            return serialize_css_style_entries(&self.entries());
        }
        if css_style_entries_have_renderer_projection(&self.entries) {
            return serialize_css_style_entries(&self.entries);
        }
        if self.side_entries.is_empty() {
            return self.block.css_text();
        }
        self.mixed_css_text()
    }

    pub(crate) fn style_resolution_text(&self) -> String {
        if self.entries.iter().any(|entry| entry.name == "all") {
            return serialize_css_style_entries(&self.entries());
        }
        if css_style_entries_have_renderer_projection(&self.entries) {
            let entries = self
                .entries
                .iter()
                .cloned()
                .map(|mut entry| {
                    if entry.value.is_empty()
                        && let Some(value) =
                            self.style_resolution_value_for_placeholder_entry(&entry.name)
                    {
                        entry.value = value;
                    }
                    entry
                })
                .collect::<Vec<_>>();
            return serialize_css_style_entries(&entries);
        }
        if self.side_entries.is_empty() {
            return self.block.css_text();
        }
        serialize_css_style_entries_with_pdb_block(&self.entries(), &self.side_entries, &self.block)
            .or_else(|| {
                serialize_css_style_entries_with_contiguous_pdb_block(
                    &self.entries(),
                    &self.side_entries,
                    &self.block,
                )
            })
            .unwrap_or_else(|| serialize_css_style_entries(&self.entries()))
    }

    /// 返回 CSSOM 和样式解析所用的文本。无额外投影时只序列化一次。
    pub(crate) fn css_text_and_style_resolution_text(&self) -> (String, String) {
        let css_text = self.css_text();
        if self.side_entries.is_empty()
            && !css_style_entries_have_renderer_projection(&self.entries)
        {
            return (css_text.clone(), css_text);
        }
        (css_text, self.style_resolution_text())
    }

    pub(crate) fn refresh_pdb_entries(&mut self) {
        if self.side_entries.is_empty()
            && !self.entries.iter().any(|entry| entry.name == "all")
            && !css_style_entries_have_renderer_projection(&self.entries)
        {
            self.entries.clear();
        }
    }

    fn pdb_entries(&self) -> Vec<CssStyleEntry> {
        self.block
            .entries()
            .into_iter()
            .map(CssStyleEntry::from)
            .collect()
    }

    fn style_resolution_value_for_placeholder_entry(&self, property: &str) -> Option<String> {
        self.block
            .property_value(property)
            .filter(|value| !value.is_empty())
            .or_else(|| {
                let (shorthand, _) = box_shorthand_from_first_longhand(property)?;
                self.block
                    .property_value(shorthand)
                    .filter(|value| !value.is_empty())
            })
    }

    fn mixed_css_text(&self) -> String {
        if css_style_entries_have_renderer_projection(&self.entries) {
            return serialize_css_style_entries(&self.entries);
        }
        serialize_css_style_entries_with_pdb_block(&self.entries(), &self.side_entries, &self.block)
            .unwrap_or_else(|| serialize_css_style_entries(&self.entries()))
    }
}

pub(crate) fn stylo_declaration_block_property_names(
    block: &moli_css_parse::CssDeclarationBlock,
) -> Vec<String> {
    (0..block.len())
        .filter_map(|index| block.item(index))
        .map(|name| canonical_style_property_name(&name))
        .collect()
}

pub(crate) fn mask_compat_property_name(property: &str) -> bool {
    matches!(
        canonical_style_property_name(property).as_str(),
        "mask"
            | "-webkit-mask"
            | "-webkit-mask-box-image"
            | "-webkit-mask-box-image-source"
            | "-webkit-mask-image"
            | "-webkit-mask-box-image-outset"
            | "-webkit-mask-box-image-slice"
            | "-webkit-mask-box-image-repeat"
            | "-webkit-mask-box-image-width"
            | "-webkit-mask-size"
            | "-webkit-mask-clip"
            | "-webkit-mask-origin"
            | "-webkit-mask-composite"
            | "-webkit-mask-position"
            | "-webkit-mask-repeat"
    )
}

/// Standard mask properties parsed and cascaded by the pinned Stylo world
/// once the same `layout.unimplemented` gate used by Blitz is enabled.
///
/// Keep the legacy `-webkit-mask-*` CSSOM surface on its existing narrow
/// compatibility path. Stylo accepts some of those names as stylesheet
/// aliases, but our CSSOM alias contract is not backed by the same declaration
/// metadata and must not be opened implicitly.
pub(crate) fn stylo_mask_property_name(property: &str) -> bool {
    matches!(
        canonical_style_property_name(property).as_str(),
        "mask"
            | "mask-image"
            | "mask-mode"
            | "mask-repeat"
            | "mask-clip"
            | "mask-origin"
            | "mask-composite"
            | "mask-position"
            | "mask-position-x"
            | "mask-position-y"
            | "mask-size"
    )
}

pub(crate) fn mask_compat_value_is_supported(property: &str, value: &str) -> bool {
    let property = canonical_style_property_name(property);
    if !mask_compat_property_name(&property) {
        return false;
    }
    let value = value.trim().to_ascii_lowercase();
    if matches!(
        value.as_str(),
        "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule"
    ) {
        return true;
    }
    match property.as_str() {
        "mask"
        | "-webkit-mask"
        | "-webkit-mask-box-image"
        | "-webkit-mask-box-image-source"
        | "-webkit-mask-image" => value == "none",
        "-webkit-mask-box-image-outset" | "-webkit-mask-box-image-slice" => value == "0",
        "-webkit-mask-box-image-repeat" => value == "stretch",
        "-webkit-mask-box-image-width" | "-webkit-mask-size" => value == "auto",
        "-webkit-mask-clip" | "-webkit-mask-origin" => value == "border-box",
        "-webkit-mask-composite" => value == "source-over",
        "-webkit-mask-position" => value == "0% 0%",
        "-webkit-mask-repeat" => value == "repeat",
        _ => false,
    }
}

pub(crate) fn webkit_transform_origin_compat_property_name(property: &str) -> bool {
    canonical_style_property_name(property) == "-webkit-transform-origin"
}

pub(crate) fn webkit_transform_origin_compat_value_is_supported(
    property: &str,
    value: &str,
) -> bool {
    if !webkit_transform_origin_compat_property_name(property) {
        return false;
    }
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    if is_css_wide_keyword_value(value) {
        return true;
    }
    pdb_value_fragment_is_supported("transform-origin", value)
}

fn is_css_wide_keyword_value(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule"
    )
}

fn pdb_value_fragment_is_supported(property: &str, value: &str) -> bool {
    crate::style_engine::ensure_stylo_browser_compat_prefs();
    let mut block = moli_css_parse::CssDeclarationBlock::default();
    block
        .set_property_with_projection(property, value.trim(), false)
        .set_result
        != moli_css_parse::CssSetResult::ParseError
}

fn css_style_entries_have_renderer_projection(entries: &[CssStyleEntry]) -> bool {
    entries.iter().any(|entry| {
        let name = canonical_style_property_name(&entry.name);
        !moli_css_parse::is_cssom_custom_property_name(&name)
            && (entry.value.is_empty()
                || moli_css_parse::css_value_may_contain_var_function(&entry.value)
                || moli_css_parse::css_value_may_contain_env_function(&entry.value))
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InlineStyleEntryKind {
    Pdb,
    Side,
}

fn style_entries_equal(left: &CssStyleEntry, right: &CssStyleEntry) -> bool {
    left.name == right.name && left.value == right.value && left.priority == right.priority
}

#[derive(Clone)]
enum OrderedCssStyleEntry {
    Pdb(CssStyleEntry),
    Side(CssStyleEntry),
}

impl OrderedCssStyleEntry {
    fn entry(&self) -> &CssStyleEntry {
        match self {
            OrderedCssStyleEntry::Pdb(entry) | OrderedCssStyleEntry::Side(entry) => entry,
        }
    }

    fn into_entry(self) -> CssStyleEntry {
        match self {
            OrderedCssStyleEntry::Pdb(entry) | OrderedCssStyleEntry::Side(entry) => entry,
        }
    }
}

struct PdbStyleEntryCandidate {
    entry_index: usize,
    normalized_entries: Vec<CssStyleEntry>,
    used: Vec<bool>,
}

pub(crate) fn serialize_css_style_entries_with_pdb_block(
    entries: &[CssStyleEntry],
    side_entries: &[CssStyleEntry],
    block: &moli_css_parse::CssDeclarationBlock,
) -> Option<String> {
    if entries.iter().any(|entry| entry.name == "all") {
        return None;
    }
    serialize_css_style_entries_with_pdb_runs(entries, side_entries, block).or_else(|| {
        serialize_css_style_entries_with_contiguous_pdb_block(entries, side_entries, block)
    })
}

fn serialize_css_style_entries_with_pdb_runs(
    entries: &[CssStyleEntry],
    side_entries: &[CssStyleEntry],
    block: &moli_css_parse::CssDeclarationBlock,
) -> Option<String> {
    let ordered_entries = ordered_css_style_entries_with_pdb_block(entries, side_entries, block)?;
    if ordered_entries_need_renderer_projection(&ordered_entries) {
        let entries = ordered_entries
            .into_iter()
            .map(OrderedCssStyleEntry::into_entry)
            .collect::<Vec<_>>();
        let css_text = serialize_css_style_entries(&entries);
        return (!css_text.is_empty()).then_some(css_text);
    }
    serialize_ordered_css_style_entries_with_pdb_runs(&ordered_entries)
}

fn ordered_entries_need_renderer_projection(entries: &[OrderedCssStyleEntry]) -> bool {
    ordered_entries_need_renderer_overflow_projection(entries)
        || ordered_entries_need_renderer_text_decoration_projection(entries)
}

fn ordered_entries_need_renderer_overflow_projection(entries: &[OrderedCssStyleEntry]) -> bool {
    let entries = entries
        .iter()
        .map(|entry| entry.entry().clone())
        .collect::<Vec<_>>();
    indexed_entry(&entries, "overflow-x")
        .zip(indexed_entry(&entries, "overflow-y"))
        .is_some_and(|((_, x), (_, y))| x.priority == y.priority)
}

fn ordered_entries_need_renderer_text_decoration_projection(
    entries: &[OrderedCssStyleEntry],
) -> bool {
    let entries = entries
        .iter()
        .map(|entry| entry.entry().clone())
        .collect::<Vec<_>>();
    [
        "text-decoration-line",
        "text-decoration-thickness",
        "text-decoration-style",
        "text-decoration-color",
    ]
    .into_iter()
    .map(|name| indexed_entry(&entries, name).map(|(_, entry)| entry.priority))
    .collect::<Option<Vec<_>>>()
    .is_some_and(|priorities| priorities.iter().all(|priority| priority == &priorities[0]))
}

fn css_style_entries_with_pdb_block(
    entries: &[CssStyleEntry],
    side_entries: &[CssStyleEntry],
    block: &moli_css_parse::CssDeclarationBlock,
) -> Option<Vec<CssStyleEntry>> {
    Some(
        ordered_css_style_entries_with_pdb_block(entries, side_entries, block)?
            .into_iter()
            .map(OrderedCssStyleEntry::into_entry)
            .collect(),
    )
}

fn ordered_css_style_entries_with_pdb_block(
    entries: &[CssStyleEntry],
    side_entries: &[CssStyleEntry],
    block: &moli_css_parse::CssDeclarationBlock,
) -> Option<Vec<OrderedCssStyleEntry>> {
    if side_entries.iter().any(|entry| entry.name == "all") {
        return None;
    }
    crate::style_engine::ensure_stylo_browser_compat_prefs();
    let block_entries = block
        .entries()
        .into_iter()
        .map(CssStyleEntry::from)
        .collect::<Vec<_>>();
    if block_entries.is_empty() {
        return None;
    }
    if entries.is_empty() {
        return Some(
            block_entries
                .into_iter()
                .map(OrderedCssStyleEntry::Pdb)
                .chain(side_entries.iter().cloned().map(OrderedCssStyleEntry::Side))
                .collect(),
        );
    }

    let mut remaining_side_entries = side_entries.to_vec();
    let mut entry_is_side = vec![false; entries.len()];
    let mut pdb_candidates = Vec::new();
    for (entry_index, entry) in entries.iter().enumerate() {
        if let Some(position) = remaining_side_entries
            .iter()
            .position(|side| style_entries_equal(side, entry))
        {
            remaining_side_entries.remove(position);
            entry_is_side[entry_index] = true;
            continue;
        }

        let normalized_entries = normalized_pdb_entries_for_style_entry(entry)?;
        if normalized_entries.is_empty() {
            return None;
        }
        let used = vec![false; normalized_entries.len()];
        pdb_candidates.push(PdbStyleEntryCandidate {
            entry_index,
            normalized_entries,
            used,
        });
    }
    if !remaining_side_entries.is_empty() {
        return None;
    }

    // Use the full PDB block to decide which ordinary declarations survive,
    // then place those active declarations back into the CSSOM side-table order.
    let mut active_pdb_entries_by_index = vec![Vec::new(); entries.len()];
    let mut pending_unanchored_pdb_entries = Vec::new();
    for block_entry in block_entries {
        let mut matched = None;
        for candidate in pdb_candidates.iter_mut().rev() {
            if let Some(normalized_index) =
                candidate.normalized_entries.iter().enumerate().rposition(
                    |(normalized_index, normalized_entry)| {
                        !candidate.used[normalized_index]
                            && style_entries_equal(normalized_entry, &block_entry)
                    },
                )
            {
                candidate.used[normalized_index] = true;
                matched = Some(candidate.entry_index);
                break;
            }
        }
        if let Some(entry_index) = matched {
            active_pdb_entries_by_index[entry_index].append(&mut pending_unanchored_pdb_entries);
            active_pdb_entries_by_index[entry_index].push(block_entry);
        } else {
            pending_unanchored_pdb_entries.push(block_entry);
        }
    }

    let mut ordered_entries = Vec::new();
    if !pending_unanchored_pdb_entries.is_empty() && pdb_candidates.is_empty() {
        ordered_entries.extend(
            pending_unanchored_pdb_entries
                .drain(..)
                .map(OrderedCssStyleEntry::Pdb),
        );
    }
    for (entry_index, entry) in entries.iter().enumerate() {
        if entry_is_side[entry_index] {
            ordered_entries.push(OrderedCssStyleEntry::Side(entry.clone()));
            continue;
        }
        ordered_entries.extend(
            active_pdb_entries_by_index[entry_index]
                .iter()
                .cloned()
                .map(OrderedCssStyleEntry::Pdb),
        );
    }
    ordered_entries.extend(
        pending_unanchored_pdb_entries
            .into_iter()
            .map(OrderedCssStyleEntry::Pdb),
    );
    Some(ordered_entries)
}

fn serialize_css_style_entries_with_contiguous_pdb_block(
    entries: &[CssStyleEntry],
    side_entries: &[CssStyleEntry],
    block: &moli_css_parse::CssDeclarationBlock,
) -> Option<String> {
    let pdb_text = block.css_text();
    if pdb_text.is_empty() {
        return None;
    }
    let mut classifications = Vec::with_capacity(entries.len());
    let mut remaining_side_entries = side_entries.to_vec();
    for entry in entries {
        if let Some(position) = remaining_side_entries
            .iter()
            .position(|side| style_entries_equal(side, entry))
        {
            remaining_side_entries.remove(position);
            classifications.push(InlineStyleEntryKind::Side);
        } else {
            classifications.push(InlineStyleEntryKind::Pdb);
        }
    }
    if !remaining_side_entries.is_empty() {
        return None;
    }
    let first_pdb = classifications
        .iter()
        .position(|kind| *kind == InlineStyleEntryKind::Pdb)?;
    let last_pdb = classifications
        .iter()
        .rposition(|kind| *kind == InlineStyleEntryKind::Pdb)?;
    if classifications[first_pdb..=last_pdb].contains(&InlineStyleEntryKind::Side) {
        return None;
    }
    let mut parts = Vec::new();
    let before = serialize_css_style_entries(&entries[..first_pdb]);
    if !before.is_empty() {
        parts.push(before);
    }
    parts.push(pdb_text);
    let after = serialize_css_style_entries(&entries[last_pdb + 1..]);
    if !after.is_empty() {
        parts.push(after);
    }
    Some(parts.join(" "))
}

fn normalized_pdb_entries_for_style_entry(entry: &CssStyleEntry) -> Option<Vec<CssStyleEntry>> {
    let mut block = moli_css_parse::CssDeclarationBlock::default();
    let value = pdb_mutation_value_for_style_entry(entry);
    let projection = block.set_property_with_projection(&entry.name, &value, entry.priority);
    if projection.set_result == moli_css_parse::CssSetResult::ParseError {
        return None;
    }
    let normalized = projection
        .entries
        .into_iter()
        .map(CssStyleEntry::from)
        .collect::<Vec<_>>();
    (!normalized.is_empty()).then_some(normalized)
}

fn pdb_mutation_value_for_style_entry(entry: &CssStyleEntry) -> std::borrow::Cow<'_, str> {
    if entry.value.is_empty()
        && moli_css_parse::is_cssom_custom_property_name(&canonical_style_property_name(
            &entry.name,
        ))
    {
        return std::borrow::Cow::Borrowed(" ");
    }
    std::borrow::Cow::Borrowed(&entry.value)
}

fn serialize_ordered_css_style_entries_with_pdb_runs(
    entries: &[OrderedCssStyleEntry],
) -> Option<String> {
    let mut parts = Vec::new();
    let mut pdb_run = Vec::new();
    let mut side_run = Vec::new();
    for entry in entries {
        match entry {
            OrderedCssStyleEntry::Pdb(entry) => {
                flush_side_run(&mut parts, &mut side_run);
                pdb_run.push(entry.clone());
            }
            OrderedCssStyleEntry::Side(entry) => {
                flush_pdb_run(&mut parts, &mut pdb_run)?;
                side_run.push(entry.clone());
            }
        }
    }
    flush_pdb_run(&mut parts, &mut pdb_run)?;
    flush_side_run(&mut parts, &mut side_run);
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn flush_pdb_run(parts: &mut Vec<String>, entries: &mut Vec<CssStyleEntry>) -> Option<()> {
    if entries.is_empty() {
        return Some(());
    }
    let mut block = moli_css_parse::CssDeclarationBlock::default();
    for entry in entries.iter() {
        let value = pdb_mutation_value_for_style_entry(entry);
        let projection = block.set_property_with_projection(&entry.name, &value, entry.priority);
        if projection.set_result == moli_css_parse::CssSetResult::ParseError {
            entries.clear();
            return None;
        }
    }
    let canonical_entries = block
        .entries()
        .into_iter()
        .map(CssStyleEntry::from)
        .collect::<Vec<_>>();
    let css_text = if pdb_run_needs_renderer_shorthand_projection(&canonical_entries) {
        serialize_css_style_entries(&canonical_entries)
    } else {
        block.css_text()
    };
    entries.clear();
    if css_text.is_empty() {
        return None;
    }
    parts.push(css_text);
    Some(())
}

fn pdb_run_needs_renderer_shorthand_projection(entries: &[CssStyleEntry]) -> bool {
    pdb_run_needs_renderer_border_side_projection(entries)
        || pdb_run_needs_renderer_text_decoration_projection(entries)
}

fn pdb_run_needs_renderer_border_side_projection(entries: &[CssStyleEntry]) -> bool {
    ["border-top", "border-right", "border-bottom", "border-left"]
        .into_iter()
        .any(|side_name| {
            let Some((_, width)) = indexed_entry(entries, &format!("{side_name}-width")) else {
                return false;
            };
            let Some((_, style)) = indexed_entry(entries, &format!("{side_name}-style")) else {
                return false;
            };
            let Some((_, color)) = indexed_entry(entries, &format!("{side_name}-color")) else {
                return false;
            };
            width.priority == style.priority && width.priority == color.priority
        })
}

fn pdb_run_needs_renderer_text_decoration_projection(entries: &[CssStyleEntry]) -> bool {
    [
        "text-decoration-line",
        "text-decoration-thickness",
        "text-decoration-style",
        "text-decoration-color",
    ]
    .into_iter()
    .map(|name| indexed_entry(entries, name).map(|(_, entry)| entry.priority))
    .collect::<Option<Vec<_>>>()
    .is_some_and(|priorities| priorities.iter().all(|priority| priority == &priorities[0]))
}

fn flush_side_run(parts: &mut Vec<String>, entries: &mut Vec<CssStyleEntry>) {
    if entries.is_empty() {
        return;
    }
    let css_text = serialize_css_style_entries(entries);
    entries.clear();
    if !css_text.is_empty() {
        parts.push(css_text);
    }
}

#[derive(Clone)]
pub(crate) struct CssFontFaceEntry {
    pub(crate) family: String,
    pub(crate) source: String,
}

impl From<CssDeclaration> for CssStyleEntry {
    fn from(declaration: CssDeclaration) -> Self {
        let value = normalize_parsed_css_style_entry_value(&declaration.name, &declaration.value);
        Self {
            name: declaration.name,
            value,
            priority: declaration.important,
        }
    }
}

impl From<moli_css_parse::CssDeclarationEntry> for CssStyleEntry {
    fn from(entry: moli_css_parse::CssDeclarationEntry) -> Self {
        Self {
            name: canonical_style_property_name(&entry.name),
            value: entry.value,
            priority: entry.priority,
        }
    }
}

fn normalize_parsed_css_style_entry_value(name: &str, value: &str) -> String {
    normalize_cssom_declaration_value(name, value).unwrap_or_else(|| value.to_owned())
}

fn normalize_cssom_declaration_value(property: &str, value: &str) -> Option<String> {
    match canonical_style_property_name(property).as_str() {
        "width"
        | "height"
        | "margin"
        | "min-width"
        | "max-width"
        | "padding"
        | "inset-inline-end"
        | "inset-inline-start"
        | "left"
        | "right"
        | "top"
        | "bottom"
        | "scroll-margin-top"
        | "scroll-padding-bottom"
        | "column-width"
        | "column-rule-width"
        | "outline"
        | "shape-margin"
            if cssom_declaration_value_is_unitless_zero(value) =>
        {
            Some("0px".to_owned())
        }
        "flex" => normalize_cssom_flex_shorthand_value(value),
        "flex-basis" => normalize_cssom_flex_basis_value(value),
        _ => None,
    }
}

fn cssom_declaration_value_is_unitless_zero(value: &str) -> bool {
    moli_css_parse::normalize_cssom_component_value_serialization(value).as_deref() == Some("0")
}

pub(crate) fn normalize_cssom_flex_basis_value(value: &str) -> Option<String> {
    let serialized = moli_css_parse::normalize_cssom_component_value_serialization(value)?;
    if serialized == "0" {
        Some("0px".to_owned())
    } else {
        Some(serialized)
    }
}

pub(crate) fn normalize_cssom_flex_shorthand_value(value: &str) -> Option<String> {
    let serialized = moli_css_parse::normalize_cssom_component_value_serialization(value)?;
    if serialized == "0" {
        Some("0px".to_owned())
    } else {
        Some(serialized)
    }
}

/// Splits top-level component values for box-like CSSOM reconstruction. Validity
/// for the shorthand or its longhands must come from Stylo/PDB.
pub(crate) fn box_shorthand_value_components(value: &str) -> Option<Vec<String>> {
    let mut input = ParserInput::new(value);
    let mut input = Parser::new(&mut input);
    let mut components = Vec::new();
    let mut component_start: Option<SourcePosition> = None;
    let mut component_end: Option<SourcePosition> = None;

    loop {
        let token_start = input.position();
        let Ok(token) = input.next_including_whitespace_and_comments().cloned() else {
            break;
        };
        if matches!(token, Token::WhiteSpace(_) | Token::Comment(_)) {
            push_box_shorthand_component(
                &input,
                &mut components,
                &mut component_start,
                component_end,
            )?;
            component_end = None;
            continue;
        }

        component_start.get_or_insert(token_start);
        if css_component_token_starts_nested_block(&token) {
            let nested: Result<(), ParseError<'_, ()>> = input.parse_nested_block(|input| {
                consume_nested_css_component(input)
                    .ok_or_else(|| input.new_custom_error::<(), ()>(()))
            });
            nested.ok()?;
        }
        component_end = Some(input.position());
    }

    push_box_shorthand_component(&input, &mut components, &mut component_start, component_end)?;
    (!components.is_empty()).then_some(components)
}

/// Splits only top-level comma layers while preserving nested component text.
/// The caller is responsible for using this only after grammar validation.
pub(crate) fn top_level_comma_separated_component_values(value: &str) -> Option<Vec<String>> {
    let mut input = ParserInput::new(value);
    let mut input = Parser::new(&mut input);
    let mut layers = Vec::new();
    let mut layer_start: Option<SourcePosition> = None;
    let mut layer_end: Option<SourcePosition> = None;

    loop {
        let token_start = input.position();
        let Ok(token) = input.next_including_whitespace_and_comments().cloned() else {
            break;
        };
        match token {
            Token::WhiteSpace(_) | Token::Comment(_) => continue,
            Token::Comma => {
                push_top_level_comma_component(&input, &mut layers, &mut layer_start, layer_end)?;
                layer_end = None;
                continue;
            }
            _ => {}
        }

        layer_start.get_or_insert(token_start);
        if css_component_token_starts_nested_block(&token) {
            let nested: Result<(), ParseError<'_, ()>> = input.parse_nested_block(|input| {
                consume_nested_css_component(input)
                    .ok_or_else(|| input.new_custom_error::<(), ()>(()))
            });
            nested.ok()?;
        }
        layer_end = Some(input.position());
    }

    push_top_level_comma_component(&input, &mut layers, &mut layer_start, layer_end)?;
    Some(layers)
}

pub(crate) fn normalize_cssom_component_value_serialization_with_spaced_slash(
    value: &str,
) -> Option<String> {
    let mut input = ParserInput::new(value);
    let mut input = Parser::new(&mut input);
    let mut parts = Vec::new();
    let mut part_start: Option<SourcePosition> = None;
    let mut part_end: Option<SourcePosition> = None;
    let mut saw_top_level_slash = false;

    loop {
        let token_start = input.position();
        let Ok(token) = input.next_including_whitespace_and_comments().cloned() else {
            break;
        };
        if matches!(token, Token::WhiteSpace(_) | Token::Comment(_)) {
            continue;
        }
        if matches!(token, Token::Delim('/')) {
            saw_top_level_slash = true;
            push_top_level_slash_component(&input, &mut parts, &mut part_start, part_end)?;
            part_end = None;
            continue;
        }

        part_start.get_or_insert(token_start);
        if css_component_token_starts_nested_block(&token) {
            let nested: Result<(), ParseError<'_, ()>> = input.parse_nested_block(|input| {
                consume_nested_css_component(input)
                    .ok_or_else(|| input.new_custom_error::<(), ()>(()))
            });
            nested.ok()?;
        }
        part_end = Some(input.position());
    }

    if !saw_top_level_slash {
        return moli_css_parse::normalize_cssom_component_value_serialization(value);
    }
    push_top_level_slash_component(&input, &mut parts, &mut part_start, part_end)?;
    Some(parts.join(" / ").trim().to_owned())
}

fn push_top_level_slash_component(
    input: &Parser<'_, '_>,
    parts: &mut Vec<String>,
    part_start: &mut Option<SourcePosition>,
    part_end: Option<SourcePosition>,
) -> Option<()> {
    let Some(start) = part_start.take() else {
        parts.push(String::new());
        return Some(());
    };
    let raw = input.slice(start..part_end?);
    parts.push(moli_css_parse::normalize_cssom_component_value_serialization(raw)?);
    Some(())
}

fn push_top_level_comma_component(
    input: &Parser<'_, '_>,
    layers: &mut Vec<String>,
    layer_start: &mut Option<SourcePosition>,
    layer_end: Option<SourcePosition>,
) -> Option<()> {
    let start = layer_start.take()?;
    let raw = input.slice(start..layer_end?);
    layers.push(moli_css_parse::normalize_cssom_component_value_serialization(raw)?);
    Some(())
}

fn push_box_shorthand_component(
    input: &Parser<'_, '_>,
    components: &mut Vec<String>,
    component_start: &mut Option<SourcePosition>,
    component_end: Option<SourcePosition>,
) -> Option<()> {
    let Some(start) = component_start.take() else {
        return Some(());
    };
    let raw = input.slice(start..component_end?);
    components.push(moli_css_parse::normalize_cssom_component_value_serialization(raw)?);
    Some(())
}

fn css_component_token_starts_nested_block(token: &Token<'_>) -> bool {
    matches!(
        token,
        Token::Function(_)
            | Token::ParenthesisBlock
            | Token::SquareBracketBlock
            | Token::CurlyBracketBlock
    )
}

fn consume_nested_css_component(input: &mut Parser<'_, '_>) -> Option<()> {
    while let Ok(token) = input.next_including_whitespace_and_comments().cloned() {
        if css_component_token_starts_nested_block(&token) {
            let nested: Result<(), ParseError<'_, ()>> = input.parse_nested_block(|input| {
                consume_nested_css_component(input)
                    .ok_or_else(|| input.new_custom_error::<(), ()>(()))
            });
            nested.ok()?;
        }
    }
    Some(())
}

pub(crate) fn background_shorthand_color(value: &str) -> Option<String> {
    let mut input = ParserInput::new(value);
    let mut input = Parser::new(&mut input);
    while let Ok(token) = input.next_including_whitespace_and_comments().cloned() {
        match token {
            Token::WhiteSpace(_) | Token::Comment(_) => {}
            Token::Ident(value) if ident_is_background_color_keyword(&value) => {
                return Some(value.to_string());
            }
            Token::Hash(value) | Token::IDHash(value) => {
                return Some(format!("#{value}"));
            }
            Token::Function(name) if function_is_color(&name) => {
                return shorthand_component_function_text(&mut input, &name);
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn border_shorthand_width(value: &str) -> Option<String> {
    let mut input = ParserInput::new(value);
    let mut input = Parser::new(&mut input);
    while let Ok(token) = input.next_including_whitespace_and_comments().cloned() {
        match token {
            Token::WhiteSpace(_) | Token::Comment(_) => {}
            Token::Ident(value)
                if matches!(
                    value.to_ascii_lowercase().as_str(),
                    "thin" | "medium" | "thick"
                ) =>
            {
                return Some(value.to_ascii_lowercase());
            }
            Token::Dimension { value, .. } if value >= 0.0 => {
                let mut css_text = String::new();
                token.to_css(&mut css_text).ok()?;
                return Some(css_text);
            }
            Token::Function(name)
                if matches!(
                    name.to_ascii_lowercase().as_str(),
                    "calc" | "min" | "max" | "clamp"
                ) =>
            {
                return shorthand_component_function_text(&mut input, &name);
            }
            Token::Number { value: 0.0, .. } => {
                return Some("0px".to_owned());
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn border_shorthand_color(value: &str) -> Option<String> {
    let mut input = ParserInput::new(value);
    let mut input = Parser::new(&mut input);
    while let Ok(token) = input.next_including_whitespace_and_comments().cloned() {
        match token {
            Token::WhiteSpace(_) | Token::Comment(_) => {}
            Token::Ident(value)
                if ident_is_background_color_keyword(&value) || ident_is_system_color(&value) =>
            {
                return Some(value.to_string());
            }
            Token::Hash(value) | Token::IDHash(value) => {
                return Some(format!("#{value}"));
            }
            Token::Function(name) if function_is_color(&name) => {
                return shorthand_component_function_text(&mut input, &name);
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn border_shorthand_style(value: &str) -> Option<String> {
    let mut input = ParserInput::new(value);
    let mut input = Parser::new(&mut input);
    while let Ok(token) = input.next_including_whitespace_and_comments().cloned() {
        match token {
            Token::WhiteSpace(_) | Token::Comment(_) => {}
            Token::Ident(value)
                if matches!(
                    value.to_ascii_lowercase().as_str(),
                    "none"
                        | "hidden"
                        | "dotted"
                        | "dashed"
                        | "solid"
                        | "double"
                        | "groove"
                        | "ridge"
                        | "inset"
                        | "outset"
                ) =>
            {
                return Some(value.to_ascii_lowercase());
            }
            _ => {}
        }
    }
    None
}

fn ident_is_background_color_keyword(value: &str) -> bool {
    value.eq_ignore_ascii_case("transparent")
        || value.eq_ignore_ascii_case("currentcolor")
        || cssparser::color::parse_named_color(value).is_ok()
}

fn function_is_color(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "rgb" | "rgba" | "hsl" | "hsla" | "hwb" | "lab" | "lch" | "oklab" | "oklch" | "color"
    )
}

pub(crate) fn ident_is_system_color(value: &str) -> bool {
    moli_css_parse::css_system_color_srgb(value).is_some()
}

/// 系统颜色关键字的计算值文字；半透明颜色（如 `Highlight`）按 Chrome 序列化为 `rgba()`，其余关键字返回 None。
pub(crate) fn system_color_css_text(value: &str) -> Option<String> {
    let [red, green, blue, alpha] = moli_css_parse::system_color_bytes(value)?;
    Some(if alpha == 255 { format!("rgb({red}, {green}, {blue})") } else {
        // 与 CSS Color 4 的 8 位透明度序列化相同：能用两位小数还原就用两位，否则三位。
        let alpha = f64::from(alpha);
        let two = (alpha / 2.55).round() / 100.0;
        let opacity = if (two * 255.0).round() == alpha { two } else { (alpha / 0.255).round() / 1000.0 };
        format!("rgba({red}, {green}, {blue}, {opacity})")
    })
}

fn shorthand_component_function_text(input: &mut Parser<'_, '_>, name: &str) -> Option<String> {
    let mut css_text = String::new();
    css_text.push_str(name);
    css_text.push('(');
    input
        .parse_nested_block(|nested| {
            serialize_shorthand_component_values(
                nested,
                &mut css_text,
                TokenSerializationType::Nothing,
            )
            .map(|_| ())
            .ok_or_else(|| nested.new_custom_error::<(), ()>(()))
        })
        .ok()?;
    css_text.push(')');
    Some(css_text)
}

fn serialize_shorthand_component_values<'i, 't>(
    input: &mut Parser<'i, 't>,
    css_text: &mut String,
    mut previous_token: TokenSerializationType,
) -> Option<TokenSerializationType> {
    let mut pending_whitespace = false;
    while let Ok(token) = input.next_including_whitespace_and_comments().cloned() {
        if matches!(token, Token::WhiteSpace(_) | Token::Comment(_)) {
            pending_whitespace = true;
            continue;
        }

        let token_type = token.serialization_type();
        if pending_whitespace {
            if !css_text.ends_with([' ', '{', '(', '[']) {
                css_text.push(' ');
            }
        } else if previous_token.needs_separator_when_before(token_type) {
            css_text.push_str("/**/");
        }
        pending_whitespace = false;
        previous_token = token_type;
        token.to_css(css_text).ok()?;
        let closing_token = match token {
            Token::Function(_) | Token::ParenthesisBlock => Some(Token::CloseParenthesis),
            Token::SquareBracketBlock => Some(Token::CloseSquareBracket),
            Token::CurlyBracketBlock => Some(Token::CloseCurlyBracket),
            _ => None,
        };
        if let Some(closing_token) = closing_token {
            let nested: Result<TokenSerializationType, ParseError<'_, ()>> = input
                .parse_nested_block(|input| {
                    serialize_shorthand_component_values(input, css_text, previous_token)
                        .ok_or_else(|| input.new_custom_error::<(), ()>(()))
                });
            nested.ok()?;
            closing_token.to_css(css_text).ok()?;
            previous_token = closing_token.serialization_type();
        }
    }
    Some(previous_token)
}

impl From<CssFontFace> for CssFontFaceEntry {
    fn from(face: CssFontFace) -> Self {
        Self {
            family: face.family,
            source: face.source,
        }
    }
}

pub(crate) fn parse_css_declaration_list(style_text: &str) -> Vec<CssStyleEntry> {
    parse_declaration_list(
        style_text,
        DeclarationParseOptions {
            canonicalize_property_name: false,
            unescape_value_semicolons: true,
            preserve_empty_values: true,
        },
    )
    .into_iter()
    .map(CssStyleEntry::from)
    .collect()
}

/// Returns the winning declaration for one property inside a declaration
/// list. This is also usable for valid properties that the Servo flavor of
/// Stylo does not expose, such as `content-visibility`.
pub(crate) fn css_declaration_list_property_value(
    style_text: &str,
    property: &str,
) -> Option<String> {
    let property = canonical_style_property_name(property);
    let mut winner: Option<CssStyleEntry> = None;
    for entry in parse_css_declaration_list(style_text) {
        if canonical_style_property_name(&entry.name) != property {
            continue;
        }
        if winner
            .as_ref()
            .is_some_and(|current| current.priority && !entry.priority)
        {
            continue;
        }
        winner = Some(entry);
    }
    winner.map(|entry| entry.value)
}

/// Returns one exact, already-canonicalized longhand from raw declaration text
/// without routing through the general CSSOM property-name canonicalizer.
///
/// `cssparser` has already decoded the declaration name, so an ASCII
/// case-insensitive comparison covers CSS property-name matching, including
/// escaped identifiers. This is the uncached fallback for renderer-only typed
/// facts; live elements normally use `CssInlineStyleDeclarationState`.
pub(crate) fn css_declaration_list_canonical_longhand_value(
    style_text: &str,
    property: &str,
) -> Option<String> {
    let mut normal = None;
    let mut important = None;
    for declaration in parse_declaration_list(
        style_text,
        DeclarationParseOptions {
            canonicalize_property_name: false,
            unescape_value_semicolons: true,
            preserve_empty_values: true,
        },
    ) {
        if !declaration.name.eq_ignore_ascii_case(property) {
            continue;
        }
        if declaration.important {
            important = Some(declaration.value);
        } else {
            normal = Some(declaration.value);
        }
    }
    important.or(normal)
}

pub(crate) fn resolve_css_url_function(value: &str, base_url: &url::Url) -> String {
    let value = value.trim();
    let Some(raw_url) = value
        .strip_prefix("url(")
        .and_then(|value| value.strip_suffix(')'))
        .map(str::trim)
    else {
        return value.to_owned();
    };
    let raw_url = raw_url
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            raw_url
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
        .unwrap_or(raw_url);
    base_url
        .join(raw_url)
        .or_else(|_| url::Url::parse(raw_url))
        .map(|url| format!("url(\"{}\")", url.as_str()))
        .unwrap_or_else(|_| value.to_owned())
}

pub(crate) fn parse_css_font_faces(css_text: &str) -> Vec<CssFontFaceEntry> {
    parse_font_faces(css_text)
        .into_iter()
        .map(CssFontFaceEntry::from)
        .collect()
}

pub(crate) fn serialize_css_style_entries(entries: &[CssStyleEntry]) -> String {
    let entries = remove_overwritten_style_entries(entries);
    let entries = serialize_all_shorthand_entries(&entries);
    let entries = serialize_background_shorthand_entries(&entries);
    let entries = serialize_overflow_shorthand_entries(&entries);
    let entries = serialize_flex_shorthand_entries(&entries);
    let entries = serialize_border_shorthand_entries(&entries);
    let entries = serialize_text_decoration_shorthand_entries(&entries);
    let entries = serialize_outline_shorthand_entries(&entries);
    let entries = serialize_list_style_shorthand_entries(&entries);
    let entries = serialize_box_shorthand_entries(&entries);
    entries
        .iter()
        .map(|entry| {
            let name = serialize_style_property_name(&entry.name);
            let value = escape_top_level_semicolons(&entry.value);
            if entry.priority {
                format!("{name}: {value} !important;")
            } else {
                format!("{name}: {value};")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
