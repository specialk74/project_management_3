---
paths:
  - "src/milestones.rs"
  - "src/ui/dialogs.rs"
  - "src/ui/grid.rs"
---

# Milestones and «Sposta»

- **Milestone / move**: right-click the top strip of a dev's column → **Aggiungi
  milestone qui**, **Aggiungi efforts…** (see `.claude/rules/bulk-fill.md`) and **Sposta** (blocco /
  efforts). «Sposta efforts» (formerly «Sposta devs»; always the whole devs) adds «Sposta inizio qua» / «Sposta fine qua» date pickers linked to the
  weeks field (`MoveDialog::Params.from: Option<MoveFrom { first, last, delta }>`,
  `None` for «Sposta blocco»; pickers show `first`/`last` shifted by `delta`).
  `make_move_devs_params(…, week)` opens with the group's **end on the right-clicked
  week** (`SelectDevs.week`), `delta = weeks_to_date(last, week)` pre-filled and
  selected (typing replaces it); a picked date sets `delta = weeks_to_date(first|last,
  day)`, typed weeks set `delta`. The group keeps its offsets (tests `move_devs_*`).
  Below them, **Sposta/Imposta inizio|fine
  progetto qua** (`bound_menu_items(app, proj, week)` in `mod.rs`: inside the period
  both, before the start only the start, after the end only the end; «Imposta» when
  the date is missing; the no-op one disabled). `bound_move_loss` lists the cells
  (any dev, effort 0 included) and milestone placements that would fall outside the
  new period: empty ⇒ `Action::MoveProjectBound` at once, otherwise
  `UiState.bound_move: Option<BoundMove>` → `bound_move_window` (`dialogs.rs`,
  «Cancella e sposta» / «Annulla»). The handler's `move_project_bound` deletes only
  those and sets the date. **Outside** the period the context menu holds only that
  item (`bound_menu`, no milestone/Sposta submenus). No menu on merged (zoom) columns. Several **different** milestones
  can share a week (`Project.milestones` is keyed by `MilestoneId`, so it's the
  *same* milestone that can't repeat within a project); the grid paints the week
  column as **N equal vertical bands**, one per milestone, ordered by id
  (`paint_milestone_bands` in `grid.rs`, `MS_BAND_MIN_W` = 4 px minimum band —
  beyond that only the first ones are drawn, the hover tooltip still lists all).
- **Cancella tutte le milestone…** (bottom of the «Aggiungi milestone qui» submenu,
  disabled when nothing is placed) → `UiState.confirm_clear_milestones:
  Option<ProjectId>` → `clear_milestones_window` (`dialogs.rs`, lists the placements)
  → `Action::ClearProjectMilestones` → `Projects::clear_project_milestones` →
  `Project::clear_milestones`: removes **only the placements** of that project
  (globals and own); milestone definitions — owned ones included — stay. Returns
  `bool` (mark changed only on a real change). Tests
  `clear_project_milestones_removes_placements_but_keeps_definitions`,
  `clear_milestones_window_asks_then_confirms`.
- **New milestone colour** (`Milestones::pick_color`): a random unused entry
  of `PALETTE` (16, all mid-luminance), else `fallback_color(seed)` (HSL hue
  from the seed, lightness bisected to the luminance with equal contrast vs
  both theme backgrounds `#1E1E1E`/`#F5F5F5`). Rule `readable_on_both_themes`
  = WCAG contrast ≥ `MIN_THEME_CONTRAST` (2.5) with each (test-only, checks
  palette + fallback in `new_milestone_colors_are_readable_on_both_themes`).
  Existing milestones and the manager's colour picker are untouched.
- **Milestone kind** (`MilestoneKind { Goal, Trigger }`, `#[serde(default)]` =
  `Goal`, so old RON files load as goals): a milestone is not only an arrival
  flag, it can be the **trigger of an event**. The kind belongs to the
  **milestone** (next to name/color), not to the placement, so it holds in every
  project. Picked at creation (**Aggiungi ▸ Milestone**, `UiState.new_milestone_kind`
  → `Action::CreateMilestone(name, kind)`) and changeable anytime in
  `milestone_manager_window` (`Action::SetMilestoneKind`). Two widgets, same items
  (`milestone_kind_items`): `milestone_kind_combo` (a `ComboBox`) **only inside
  windows**, and `milestone_kind_submenu` (a `SubMenuButton` «Tipo: … ⏵») **inside
  toolbar menus** — a `ComboBox` there breaks, because its dropdown lives in its
  own layer and the menu (`CloseOnClickOutside`) reads the click as "outside" and
  closes before the item is even selected (egui 0.34–0.37; guarded by the test
  `milestone_kind_submenu_keeps_the_add_menu_open`). On screen the kind only shows
  as an **icon before the name** in the grid's «Aggiungi milestone qui» menu
  (`MilestoneKind::icon()` — `⚑` / `⚡`, glyphs already covered by egui's bundled
  fonts, checked by `milestone_kind_icons_are_renderable`); the week column itself
  is unchanged. In **PDF/SVG** `pole_tip` draws the usual triangular pennant for
  `Goal` and a **mini lightning bolt** (6-point polygon) for `Trigger`, same color,
  same pole/label/arch layout.
- **Milestone categories** (`MilestoneCategory { Internal, External }`, field
  `Milestone.categories: Vec<MilestoneCategory>`, `#[serde(default,
  skip_serializing_if = "Vec::is_empty")]`): **print-only** metadata — the grid
  ignores them. **Empty = Internal**, so old RON files keep printing as before;
  `Milestone::has_category` / `effective_categories` apply that fallback and
  `Milestones::set_category(id, cat, on)` normalizes through
  `normalize_categories` (ordered, deduped, **never empty** — dropping the last
  one falls back to Internal, and the UI disables that last toggle). Picked at
  creation (**Aggiungi ▸ Milestone**, `milestone_categories_submenu` →
  `UiState.new_milestone_categories` → `Action::CreateMilestone(name, kind,
  categories)` → `Milestones::add_with`) and editable per row in
  `milestone_manager_window` (`milestone_categories_toggles` compact Int/Ext
  selectable labels → `Action::SetMilestoneCategory`). Same two widgets rule as
  the kind: a **submenu** inside toolbar menus, plain widgets inside windows.
- **Project-owned milestones** (`Milestone.owner: Option<ProjectId>`,
  `#[serde(default, skip_serializing_if = "Option::is_none")]`, so old files load
  as global): `None` = system-wide milestone, `Some(p)` = private to that project.
  `Milestones::list_for_project(p)` (globals + `p`'s own) drives the grid's
  «Aggiungi milestone qui» menu — `list()` stays "everything" and is what the
  manager shows, with the owner's `project_label` beside the name. Created only
  from that grid menu: a `milestone_categories_submenu` («Categorie: …», bound to
  `UiState.new_project_milestone_categories`, remembered across insertions) over
  the `add_field` «Nuova milestone solo qui…» →
  `Action::CreateProjectMilestone { proj, week, name, categories }` →
  `add_owned(name, Goal, categories, Some(proj))` **plus** `add_project_milestone`
  (created and placed in one go; kind/color are adjusted later in the manager,
  and so are the categories if needed). The submenu's toggle rule lives in the
  free fn `toggle_category` (ordered, deduped, never empty), shared with the
  toolbar path and unit-tested. The scope is
  fixed at creation — there is no global⇄project switch. `App::validate` reports
  a placement whose milestone belongs to another project.
  **Menu gotcha**: that submenu is built with `SubMenuButton` +
  `MenuConfig::close_behavior(CloseOnClickOutside)` — a context menu defaults to
  `CloseOnClick`, which closes the whole menu the moment you click **into the
  text field**, so the name could never be typed (caught by, and guarded with,
  `project_milestone_field_keeps_the_context_menu_open`, which drives real
  right-click/click/type/Enter events). `add_field` returns the text field's
  `Response` for that test.
