---
paths:
  - "src/rules.rs"
  - "src/rules_text.rs"
  - "src/ui/rules.rs"
---

# Automation rules

- **Automation rules** (MIGLIORAMENTI #58, phases 1–5; `src/rules.rs`, window
  `src/ui/rules.rs`, Aggiungi ▸ Regole di automazione…): `App.rules: Rules`
  (`BTreeMap<RuleId, Rule>` + `last_id`, `#[serde(default, skip_serializing_if
  = "Rules::is_empty")]`, globals in `sync_merge`/`undo_diff`). `Rule { name,
  enabled, scope: RuleScope { All, Category, Priority, Project }, target:
  Target { Milestone(m), ProjectStart, ProjectEnd }, anchor: Anchor {
  DevStart(d), DevEnd(d), FirstEffort, LastEffort, ProjectStart, ProjectEnd,
  FirstMilestone, LastMilestone, Milestone(m) }, offset_weeks }` = target
  placed at anchor week + 7·offset. In the file the target is `goal`;
  phase-1 rules (`target: (id)`, milestone only) still load through `#[serde(from
  = "RuleFile")]` (+ `plain_some`, RON wants `Some(…)` for options; `untagged`
  enums don't work with RON) — test `old_rules_with_a_milestone_target_still_load`.
  Engine = `Ctx::resolve(Target)` with a memo over targets: dates and
  milestones can depend on each other (date anchors resolve the governed date;
  First/LastMilestone resolve every placed or governed milestone **except the
  target itself**), cycles are blocked. A governed **date** with a missing
  anchor keeps its current value (never cleared); rules never touch effort
  cells. Grid: governed dates can't be edited (`draw_project_info` right-click
  on Inizio/Fine does nothing, tooltip `rule_date_tip`; `bound_menu` items
  disabled). **Phase 3** (`Target::kind()` → `RuleKind { Aligned, AddDev,
  MoveDev }`; `anchor_fits(target, anchor)` filters the anchor combo and is
  auto-applied when the target changes kind): `Target::AddDev(b)` + condition
  `Anchor::DevPresent(a)` (a ≠ b) — `required_devs(app, proj)`, applied at the
  start of `apply` until a fixed point (chains), never removes; the dev manage
  window disables removing a required dev (test
  `a_dev_required_by_a_rule_cannot_be_removed`). `Target::DevStart(b)` =
  **on demand only** (excluded from `governing`/`apply`): `pending_moves(app,
  id) -> Vec<DevMove { proj, dev, from, to, outside }>` (anchor resolved with a
  `Ctx`; anchors on b itself or First/LastEffort don't fit) → «Applica ora…»
  (`UiState.rule_preview` → `rule_preview_window`) → `Action::ApplyRuleNow` →
  `apply_moves` → `Projects::shift_dev` (`SingleDev::shift_weeks` of every week,
  no truncation: hours outside the period stay, flagged in the preview).
  Tests in `rules.rs`, `rule_preview_lists_the_moves_and_applies_them`.
  **Phase 4 (warnings)**: `Target::Check(point: Anchor, Cmp { NotBefore,
  NotAfter })` (`RuleKind::Warning`, changes nothing; `Anchor` now derives
  `Ord`/`Hash`) — `warnings(app, proj) -> Vec<RuleWarning { rule, text }>`
  (point and anchor resolved with a `Ctx`, only when both exist; text via
  `anchor_label`, shared with the window's option labels), `all_warnings(app)`.
  Shown: «⚠» right of the tripletta in `draw_project_info` (tooltip list, click
  → window), a toast only for **new** (project, rule) pairs via
  `PjmApp::refresh_warnings(notify)` (true in `mark_changed`; false in
  `reset_undo` and `restore_snapshot`; `UiState.known_warnings`), and
  `rule_warnings_window` (Vista ▸ Avvisi delle regole…, or «⚠ Avvisi (N)…» in
  the rules window; project link → `jump_to_project`). In the rules window's
  detail a `Check` shows point + comparison combos. Tests `warning_rules_flag_violations_only_when_both_points_exist`,
  `rule_warnings_notify_new_ones_and_show_in_grid_and_list`,
  `warning_rule_row_shows_point_comparison_and_count`.
  **Phase 5**: `src/rules_text.rs` — `export_rules(app)` (one `[regola]` block
  per rule, `chiave = valore`, references **by name** in quotes, `\"` escape;
  `target_text`/`anchor_text`/`scope_text` also used by the log) and
  `parse_rules`/`import_rules(app, text) -> ImportReport { added, duplicates,
  errors }` (adds, skips identical rules, every bad block reported with its
  line; keywords lowercase, names case-insensitive; a project-owned milestone
  is `milestone "X" del progetto "ABC"`). `rules::diagnose(app, when)` = the
  «Log…» text: per rule header + missing refs / bad anchor / disabled, then per
  in-scope project `diagnose_project` (placed / anchor missing with
  `missing_reason` / beaten by a more specific rule / cycle / move pending /
  warning or respected), out-of-scope projects counted. Window buttons →
  `Action::ExportRulesText` / `ImportRulesText` (rfd pick → `PjmApp::import_rules_text`,
  toast + `UiState.rules_import_errors` → `rules_import_report_window`) /
  `ExportRulesLog` (`save_export_dialog`). Tests in `rules_text.rs`,
  `diagnosis_explains_why_a_rule_does_or_does_not_act`,
  `rules_text_import_reports_and_buttons_send_actions`.
  **Project status** (MIGLIORAMENTI #59): `Rule.inactive: Inactive {
  on_hold, closed }` (`#[serde(default, skip_serializing_if =
  "Inactive::is_none")]`, default = **active projects only**); every engine
  path uses `Rule::applies_to(app, proj)` = `scope.matches` &&
  `inactive.allows(status)` (never `scope.matches` alone). A project that
  leaves the allowed states keeps its placements/dates, just ungoverned.
  Window: `states_combo` (`STATE_CHOICES`) beside the scope combo; text form
  `stati = attivi[, on-hold][, closed]` (`states_text`/`parse_states`, line
  optional, «attivi» required). Tests
  `rules_act_only_on_active_projects_unless_asked`,
  `inactive_states_round_trip_and_default_to_active_only`,
  `states_round_trip_and_bad_values_are_reported`.
  **Preview on activation**: row edits go through `update_or_confirm` — when
  the edited rule is enabled and the change is activation / scope / states /
  target / anchor (not offset or name), `rules::preview_changes(app, id,
  &rule)` (apply on two clones, `changes_between` diffs devs, start/end,
  milestones → `Vec<RuleChange { proj, text }>`) and, if non-empty, sets
  `UiState.rule_activation: Option<RuleActivation>` instead of sending
  `UpdateRule`; `rule_activation_window` («Attivare/Modificare la regola?»,
  via `confirm_window`) sends it on «Applica». `RuleActivation { pending:
  RulePending { Update { id, rule, was_enabled } | Import(ImportPlan) },
  changes }`: **text import** goes through it too — `PjmApp::import_rules_text`
  = `rules_text::plan_import` (parse + dedupe, nothing added) →
  `rules::preview_added` (both previews share `preview_with`) → window
  «Importare le regole?» → `Action::ImportRules(plan)` → `finish_import`
  (`ImportPlan::apply`, toast + report); no changes ⇒ imported at once;
  «Annulla» ⇒ info toast. `import_rules` is now `#[cfg(test)]`.
  **Orphans** (disable / delete / narrow): `rules::orphans(app, id,
  after: Option<&Rule>) -> Vec<Orphan { proj, milestone, week }>` = placements
  governed by `id` that **no** rule would govern with `after` in its place
  (`None` = deleted; a clone with the new rules, `governing` only, no
  `apply`); a milestone taken over by another rule isn't one. `update_or_confirm`
  now triggers on any structural change (enabled flip too): `changes` when
  the rule ends enabled, `orphans` when it was enabled; 🗑 →
  `delete_or_confirm` (`RulePending::Delete(id)`). `RuleActivation` carries
  `orphans` + `remove_orphans` (checkbox «Toglile dai progetti», off by
  default); «Applica» pushes the rule action **then** one
  `RemoveProjectMilestone` per orphan (one undo step). Dates and added devs
  are never offered for removal. The `DeleteRule` toast is just «Regola …
  eliminata.». Tests `orphans_are_placements_no_rule_would_govern_any_more`,
  `deleting_a_rule_asks_whether_to_remove_its_milestones`.
  **Mark in the grid**: `RULE_MARK` («⚙», `mod.rs`). `draw_dev_cells` computes
  `governing(app, proj)` once per dev block (skipped when there are no rules);
  per column the private `rule_notes_here(app, &governed, &ms_here, is_start,
  is_deadline)` lists governed milestones / start / end there and, if any,
  `paint_rule_mark` draws «⚙» (`bg()` on a `text()` disc, readable on any
  band) at the right end of the top `ROW_H` strip; the notes are appended to the
  strip's tooltip (`draw_milestone_strip(…, rule_notes, …)`, also on merged
  columns). `draw_project_info` prefixes governed «Inizio:/Fine:» with «⚙ ».
  Test `governed_milestones_and_dates_are_marked_in_the_grid`.
  **Rules of one project**: `rules::project_rules(app, proj) ->
  Vec<ProjectRuleLine { rule, applies, text }>` (every rule: applying ones
  with `diagnose_project`, the others with the reason — missing refs via the
  new `missing_refs` (also used by `status`), bad anchor, «spenta», out of
  scope, status excluded); `project_is_governed` = a governed target that is
  **present** (placed milestone, existing date) or a required dev — not just
  `governing` non-empty, which an «All» rule makes true everywhere.
  `rules_text::rule_summary` = one-line rule. UI: «⚙» right of the tripletta
  (left of «⚠») when governed, and «Regole di questo progetto…» at the bottom
  of the milestone strip context menu → `UiState.project_rules:
  Option<ProjectId>` → `project_rules_window` (recomputed each frame, «Non
  agiscono qui» in a `CollapsingHeader`, button to the rules window). Tests
  `project_rules_explain_each_rule_from_the_project`,
  `rule_summary_reads_like_the_text_format`,
  `project_rules_window_opens_from_the_tripletta_mark`.
  **Window filters** (session only): `UiState.rules_search` /
  `rules_type_filter: RuleTypeFilter { All, Milestone, Date, Dev, Warning }` /
  `rules_enabled_filter: RuleEnabledFilter` (types in `mod.rs`), a row above
  the grid; `rule_passes_filters(app, id, rule, search, type, enabled)`
  searches `rule_label` + `rule_summary` (lowercased for `search_matches`);
  «N di M regole» and «✖ Filtri». **Status column**: `RuleStatus` also has
  `excluded_state` (enabled rule, in scope, status not allowed), `beaten`
  (aligned: applies but another rule governs the target) and `no_anchor()`
  (= governed − placed); `status_text` appends them with « · » and explains
  each in the tooltip. Tests
  `status_counts_no_anchor_beaten_and_excluded_projects`,
  `rules_window_filters_by_search_type_and_enabled`.
  **Warning lists + Blocca**: `Rule.check: CheckOpts { points, anchors, block }`
  (`skip_serializing_if = "CheckOpts::is_default"`, also in `RuleFile`) =
  the **extra** points/anchors of a `Check` (first point stays in
  `Target::Check`, first anchor in `Rule::anchor`, so `Target` stays `Copy`);
  `Rule::points()` / `anchors()` (deduped; extras only for `Check`),
  `fits()` (replaces `anchor_fits(r.target, r.anchor)` everywhere),
  `blocks()`. `warnings` checks **every pair** and `RuleWarning` carries
  `point`, `anchor`, `gap` (days past the limit). `missing_refs`,
  `using_milestone/using_dev` include the extras. **Blocking**:
  `PjmApp::apply_guarded` (the action loop; not for Undo/Redo) stores
  `UiState.block_base: Option<BlockBase { app, changed, undo_dirty }>` when
  `rules::has_blocking`; `mark_changed`, after `rules::apply`, calls
  `rules::block_regression(&base.app, &self.app)` (pairs of blocking rules:
  new key or larger `gap` ⇒ message; skipped when `rules` differ — rule
  edits never block) and on `Some` restores app/changed/undo_dirty, toasts a
  warning and returns before `refresh_warnings`. Window: `multi_anchor_combo`
  (checkbox per item, last can't be unticked) for points and anchors of a
  warning, «Blocca» checkbox in the detail. Text:
  comma lists via `split_list` (quote-aware) / `parse_anchor_list`,
  `rule_target_text` / `rule_anchor_text`, `blocca = sì`. Tests
  `warning_lists_check_every_pair`,
  `block_regression_spots_new_and_worse_violations_only`,
  `warning_lists_and_block_round_trip`,
  `blocking_rule_reverts_the_whole_action_that_violates_it`,
  `rules_window_has_the_block_checkbox_for_warnings`.
  **Window layout = list + detail** (it used to be one wide `egui::Grid` row
  per rule that overflowed horizontally): `rules_window` (default width
  `RULES_WINDOW_W` 1100) = `rules_toolbar`, a closed `CollapsingHeader` with
  `RULES_HELP`, `rules_filters`, then `horizontal_top`: left
  `RULES_LIST_W` (380) vertical `ScrollArea` of `rule_list_item` (Attiva
  checkbox → `update_or_confirm`, name / `rule_summary` / `status_text` as
  click-sensing labels → `UiState.rule_selected`), right `rule_detail` (a
  two-column `Grid`, one field per row, all combos `RULE_FIELD_W` 320:
  Attiva, Nome, Progetti + stati, Cosa, Controlla + confronto (warnings),
  Ancora / Se, Settimane (not for AddDev), Blocca (warnings), Stato; then
  Applica ora / Clona / 🗑 Elimina). Selection defaults to the first shown
  rule; `Action::AddRule` selects the new rule. Test helper `text_rect`.
  Tests `rules_window_fits_a_1536_px_screen`,
  `rules_window_selects_a_rule_from_the_list`.
  **Coloured dev / milestone names**: `ref_job(app, text, plain, font) ->
  LayoutJob` (`ui/rules.rs`) colours every name that follows the word «dev» /
  «milestone» (keyword case-insensitive, optional `"`, longest name first,
  word boundaries) — dev in `dev_color` (its bg colour), milestone in its
  colour, both through `rule_ref_text` (theme-aware: dark theme lum < 90 ⇒
  lightened, light theme lum > 130 ⇒ darkened; `g`) — on `rule_ref_bg(dev)`
  (`ui_style.rs`: dark theme `RULE_REF_DEV_BG` blue-grey / `RULE_REF_MS_BG`
  brown, light theme `RULE_REF_DEV_BG_LIGHT` / `RULE_REF_MS_BG_LIGHT`
  pale blue / pale amber); the rest gets `plain` (`PLACEHOLDER` = the
  widget's colour). The one-line summary (list + «Regole — ABC») uses
  `rule_summary_font` = Small + `RULE_SUMMARY_FONT_DELTA` (2). One rule for every text: `ref_choice_combo` (target and
  single anchor; plain `choice_combo` = `combo_with` with a plain formatter)
  and `multi_anchor_combo` (now takes `app`) — items and selected text —,
  the list summary, `project_rules_window` (summary + result) and
  `rule_warnings_window`. Milestone targets are labelled «Milestone X» so the
  keyword is there. Tests `rule_texts_color_dev_and_milestone_names`,
  `rule_name_chips_follow_the_theme`,
  `rule_summary_is_a_bit_larger_than_small_text` (tests
  read whole galley texts, so labels stay whole strings). Tests
  `preview_lists_what_a_rule_would_change`,
  `activating_a_rule_shows_the_changes_before_applying`,
  `importing_rules_that_change_projects_asks_first`.
  **«All but …»**: `RuleScope::AllExcept(Vec<ProjectId>)` (`excluded()`), rank
  between `All` and `Priority` (ranks now All 0 < AllExcept 1 < Priority 2 <
  Category 3 < Project(s) 4); in `scope_combo` the «Tutti i progetti tranne…»
  entry turns the project checkboxes into exclusions; text form `tutti tranne
  "ABC", "XYZ"` (also empty). Tests `all_except_skips_the_excluded_projects`,
  `all_except_round_trips`, `rules_window_all_except_excludes_the_ticked_project`.
  **Several projects per rule**: `RuleScope::Projects(Vec<ProjectId>)` (old
  `Project(p)` still loads and works; `RuleScope` is no longer `Copy`;
  `matches`/`rank` take `&self`, rank 3 like `Project`; `projects()` lists
  them). Window: custom `scope_combo` (single choices + one checkbox per
  project; unticking the last → `All`), `auto_scope` forces
  `Projects(vec![owner])` for project-owned milestones; text form `progetti
  "ABC", "XYZ"`. **Clona** button → `cloned_rule` (same values, «… (copia)»,
  disabled) → `Action::AddRule`. Tests
  `a_rule_can_cover_several_chosen_projects`,
  `several_projects_round_trip_and_bad_lists_are_reported`,
  `rules_window_picks_several_projects_and_clones_a_rule`. **Always aligned**: `rules::apply(&mut app)` runs inside
  `PjmApp::mark_changed` (so after every mutating action, before the undo
  snapshot — Undo reverts the effect too) and in `reset_undo` (file opened /
  reloaded / merged: `changed = true` if it moved something). Per project,
  `governing(app, proj)` picks for each milestone the enabled rule with the
  highest `scope.rank()` (Project 3 > Category 2 > Priority 1 > All 0, ties =
  older), only if the milestone is `available_for` that project;
  `evaluate` resolves chains with a memo and marks cycles (and rules depending
  on them) as `blocked` (left untouched). The target **exists iff the anchor
  exists** (dev anchors via `effort_span`, > 0 hours). Grid: in «Aggiungi
  milestone qui» governed milestones are disabled (place and «Rimuovi»), tooltip
  with `rule_label`. Window (now list + detail, see below; `choice_combo` for
  scope / target / anchor — a project-owned target forces the scope to
  `RuleScope::Project(owner)` via `auto_scope` (scope combo disabled, also
  applied to `new_rule` and to existing rules when the window draws; test
  `project_milestone_rules_get_the_project_as_scope`), `DragValue` for weeks, name buffered in
  `UiState.rule_names` and committed on lost focus) → `Action::AddRule` (new
  rules start **disabled**) / `UpdateRule` / `DeleteRule` (placements stay);
  status from `rules::status` (placed/governed, blocked, missing refs, also in
  `App::validate`). Deleting a milestone used by a rule asks first
  (`confirm_delete_milestone_window`); deleting it or a used dev toasts a
  warning. Tests in `rules.rs` and `rules_apply_on_every_change_and_undo_with_it`,
  `opening_a_file_aligns_it_to_the_rules`,
  `rules_window_adds_rules_and_shows_their_status`.
