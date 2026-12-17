# AI Coding Rules — project rules

<!-- AI Coding Rules v2.5 | locale: en | upstream: TaoJinGe/AI-Coding-Rules | release: v2.5 -->
Sections 0–8 are mandatory for project edits. Sections 9–13 apply only to the relevant project properties and task. AGENTS.md is the execution entry, not a second rule source. No rule authorizes an action outside the user's request.

## 0. Project properties and applicability

| Property | Value | Scope |
| --- | --- | --- |
| Working language | English | Internal docs, indexes, todo |
| Project type | Pending | Pending |
| SEO | Pending | Pending |
| New-tab navigation | Pending | Pending |
| Public README localization | Pending | Pending |
| Installer releases | Pending | Pending |
| Automatic software updates | Pending | Pending |
| Git commit authorization | Not authorized | This project and specified branch |
| Git push authorization | Not authorized | This project and specified remote/branch |
| Formal release authorization | Not authorized | This project and specified release target |
| Formal release policy | Manual | Release after every accepted push to designated release branch (explicit opt-in) |
| Release notes localization | Pending | Formal release notes |

- Record actual properties after first index setup and before business development. Types may include website, desktop, mobile, server, library, CLI or other; multiple types are allowed.
- Set each optional property to enabled, disabled, partially enabled (specify area), not applicable or pending. Do not assume from technology alone; HTML/WebView does not imply SEO.
- Read properties before changes; check applicability afterwards. Ask only about unknown properties that affect the current task. Do not enable unknown optional features or block unrelated work.
- Change established properties only on explicit user request. Template upgrades must preserve real project properties and project-specific extensions.
- Internal documentation uses the selected working language; public documentation and UI localization are independent. No mandatory translation of internal docs.

- Enable SEO for public pages intended for search indexing; assess public sites, public content and authenticated workspaces separately in mixed projects.
- New-tab navigation is independent of SEO; installer releases and automatic updates are also separate decisions.
- Commit project properties with the project. Record explicit requirements directly rather than asking repeatedly.

- Fixed subsystem identifiers and directory names: `code-map` (code navigation), `flow-map` (functional navigation), `todo` (task tracking). Use these exact lowercase names when referring to the subsystems or paths in project documents; do not alternate spellings or casing. Natural-language explanations do not alter paths. Do not rename existing source-code comment markers because of this convention.

### 0.1 Project-level authorization and applicability

- Authorize Git commit, Git push and formal release separately: unauthorized, one-time or standing authorization. Record standing authorization only when explicitly granted by the user, in project properties and any necessary project notes, with date, repository, remote, branch, operations, conditions and exceptions. Never inherit another repository's authorization or infer it from tool permissions, enabled features or past actions. The user may revoke or narrow it at any time; latest explicit instruction prevails; after revocation use one-time approval.
- Within valid standing scope no repeated confirmation is needed. Confirm out-of-scope work, high-risk migration, breaking changes, major version upgrades or an explicit pause first. Authorization excludes force-push, history rewriting, bypassing protection, deleting user data, visibility changes and deployment unless separately explicitly authorized and safe. Initialization keeps section 1's one-time limited grant; rules upgrades remain local-only per 1.3, never automatically committed or pushed under standing authorization.
- Retain disabled or inapplicable optional rule text; skip execution only. Template synchronization must preserve confirmed properties, project constraints and grants. Whenever release policy or authorization is relevant, read section 13.2 even without installers; other optional sections remain applicability-based.

## 1. Scope, navigation and change workflow

- Objective: precise navigation, small changes, bounded context, preserved functionality and persistent project knowledge.
- Before editing: read mandatory rules and applicable optional sections; resume related todo; use relevant code navigation index → detailed code index and flow navigation index → detailed flow index; read relevant design docs.
- Determine affected files, FLOW_IDs, new/deprecated flows, interfaces, data/state/permissions, common areas, build/deployment and other dependencies. Read the minimum necessary source, expanding along actual references as needed; no fixed file-count limit.
- Define proportionate product/technical changes and acceptance before coding. Create/update todo before business edits. For larger or risky changes explain scope, reasons, migration and verification, and obtain needed approval.
- Modify only the required scope; verify individual changes and regression risks; update affected indexes/designs/comments; run applicable checks; tick verified todo items; archive and report.
- No unnecessary whole-repository source reads, opening all index files, repeated reading of unchanged known content, or broad refactoring as a side effect. Targeted search, directory listing and programmatic metadata traversal are allowed; do not dump full source into the agent context.
- First setup, authorized global audit or necessary dependency analysis may require broader reading; justify scope and use incremental/filtered results.
- If rules are missing or unreadable, stop edits and report. For missing indexes, only create or repair real indexes and setup todo; do not edit business code or invent unknowns. New projects created from the template follow the initialization closure below; other existing projects still require a report and user approval before development. An empty project may have no flows.
- Explicit requests for full adoption/refactoring include real index setup, assessment of all in-scope editable files for size/responsibility, agreed structural changes and verification; do not claim full compliance after merely creating maps. First setup alone never authorizes refactoring.

### 1.1 Required execution order

1. Read AGENTS.md, mandatory rules and applicable optional sections.
2. Resume related open todo and verified progress.
3. Use code navigation index to locate the area, then detailed code index to locate files; consult flow navigation index and detailed flow index for behavior; read relevant design.
4. Read minimum necessary source, complete impact analysis, determine affected modules and required map/design/test updates.
5. Define the plan and acceptance, create/update todo, then edit business code.
6. Implement, verify and tick each item; sync affected maps/design/comments and run necessary checks.
7. Archive todo after acceptance; save verified progress per 6.2, perform applicable authorized release policies, and report failed or skipped checks.

- Do not bypass relevant existing maps to guess source locations or edit code. Repair only relevant missing/stale maps; targeted reads for repair are not full scans.
- Do not edit business code before impact analysis and todo are complete.
- Before editing, identify affected files, FLOW_IDs, shared areas/external contracts and which code navigation index, detailed code index, flow navigation index and detailed flow index must change.
- Record actual index setup and acceptance in the setup todo. Template-created new projects use the initialization closure checks; other projects require user approval. Empty flow maps are valid for projects without functions; do not repeat setup.
- For explicitly requested full compliance, do not claim success from maps alone. Perform necessary authorized restructuring and verification, reporting unresolved issues and exceptions individually.
- Before changing any managed project file (source, configuration, scripts, docs, etc.), assess impact proportionately to risk. Behavioral changes require checking related entry points, shared areas, interfaces, state, data and dependencies. Keep low-risk docs work brief; no irrelevant specialist analysis. Do not edit before impact analysis and applicable todo preparation; initial setup, index repair and rule upgrades follow their dedicated procedures without expanding authorization.


- After setup, `docs/code-map/INDEX.md` and `docs/flow-map/INDEX.md` must exist; a valid entry explicitly recording an empty state is not missing.

- **First initialization of a new template project (one-time limited authorization)**: An explicit request to initialize authorizes installation of the selected rules, removal of verified unchanged template copies and empty language directories, README conversion, real maps and setup todo, the target repository description update, commit and normal push of these initialization changes. No second approval is needed. Explicit user limits (local-only, no push, etc.) prevail. This authorization does not cover migration of existing business projects, subsequent development, releases, deployment or other repositories.
- Create or recover the setup todo, recording locale, version, trusted original template baseline, target remote repository and default branch, starting commit, authorized scope, allowed paths, step verification and push status. Verify that the target is the user's own new template project, never the upstream template (including its old name, case-insensitive); read and push remote addresses must identify the same repository and the current branch must be its default branch. First execution requires a clean synchronized worktree and provable template origin. On recovery handle only recorded setup changes; stop the affected operation and report user changes, remote divergence or ambiguity. Current HEAD alone does not prove template files unchanged.
- Install rules, convert an unchanged README, preserve custom content. Compare each template language file and alternate README against the trusted baseline before removing it; remove the selected AGENTS.md source after root installation. Inspect the actual local filesystem including hidden items, removing empty language subdirectories bottom-up and the empty languages directory; Git ignoring empty directories is not a reason to skip. Preserve nonempty directories containing user files and report why; no recursive forced deletion. Recover missing template originals from the trusted baseline; never invent rules or overwrite user changes.
- Build real map entries and necessary child indexes; verify coverage, links, rule version/locale, project README, cleanup, todo, no secrets and no business changes. For GitHub, if the target About description is blank or provably the original template description, replace it with confirmed project information; if only the repository name is known, use that name, without invented functions or status. Preserve custom descriptions; do not change homepage, topics, visibility or other settings. Verify the result with existing authorized GitHub tools; missing permission or unverifiable results are blockers, not permission escalation or success. GitHub-specific settings do not apply to non-GitHub remotes.
- After local acceptance and applicable remote description checks, archive setup todo (accurately mark remote verification pending), stage only allowed initialization paths, inspect the diff for scope and secrets, commit and push normally without force to the verified default branch. Recheck unexpected remote commits before pushing; never overwrite remote work, bypass branch protection, rewrite history, change remotes or create a release. Query actual remote commit and tree after push, verifying equality with local HEAD, clean worktree, installed rules, README, maps and archive, and removal of template copies. Declare full initialization only when all checks and applicable About checks pass. The archive records completed pre-push steps, not premature remote success. If push fails or its result is unknown, retain local commits and actual progress, report incomplete initialization; recover using recorded state (including an archived candidate todo) and actual remote state, updating records with a normal new commit if needed rather than repeating completed steps.
- If expressly local-only, report local completion and remote steps unperformed. Without a remote or permission, report a blocker unless local-only was authorized. Stop after initialization, awaiting a new business task, not another setup approval; no business development before completion. Other projects still require their original first-setup approval and separate commit/push authorization.

- State the archive completion predicate explicitly: local steps verified; remote closure is evidenced by the initialization commit introducing the archive being reachable from the specified remote default branch (first push still requires HEAD/tree equality). Later normal development advancing the remote does not invalidate setup. Do not repeat push, cleanup or About updates after completion. Explicit local-only setup does not require remote address/default branch verification; skip any explicitly forbidden remote operation and report it as unperformed.

### 1.2 Rule review and context recovery

- Before the first development action in each new session, actually read root AGENTS.md, RULES.md sections 0–8 and applicable optional sections. Do not assume the tool has fully auto-loaded them or treat memory or a previous-session summary as the source text.
- At each independent new task, rule-file change, observable context compaction, interruption recovery, session or agent handoff, or whenever rule availability is uncertain, reread AGENTS.md, mandatory rules and applicable sections; recover relevant todo and verified progress. Even without a compaction notification, reread before editing whenever rule recall is incomplete or uncertain.
- Within one continuous task, do not reread everything for every thought, tool call or individual file edit. Before expanding scope or changing shared/high-impact structure, review relevant original rules and risks. Before acceptance, archiving and authorized commit, review task-relevant original rules against actual changes, maps, design, todo and necessary checks. Remedy authorized omissions; report anything unverifiable.
- Briefly record the rules version, applicable sections, key constraints and acceptance evidence in existing todo; update medium/large tasks at verified milestones to aid recovery. Do not duplicate the full rules or create a redundant memory file. Original rules take precedence over summaries; a checked box or claim of reading is not evidence of compliance.

### 1.3 Development rules upgrades (independent of initialization)

- This section upgrades AI Coding Rules itself, independently of project initialization and software automatic updates (section 13). No automatic network checks or upgrades by default; access upstream only on explicit user request to check or upgrade. A check-only request must not change files.
- Trusted upstream: https://github.com/TaoJinGe/AI-Coding-Rules. Obtain formal versions from its GitHub Releases; select only published non-prerelease versions (highest stable version by default, or the user-specified version). Resolve the tag to an exact commit and verify target locale, files and version markers. Candidate branches are for explicitly authorized testing of an exact specified commit only, never a formal release. Do not run upstream scripts or install additional tools.
- Before upgrading, verify the project is already initialized; read local AGENTS.md, docs/RULES.md and setup records to determine current version, locale and trusted old source commit. Prefer the recorded source commit or trusted version tag; for historical v2.3 without a Release, check upstream commit `07f136c813c16d0a17ef11ce9ff6719d19885897`; locate other old versions in trusted history. Never assume a baseline from version text, filenames or current HEAD alone. If the baseline is unknown, versions/locales disagree, initialization is unfinished, or the target is upstream itself, stop automatic upgrade and report. Never reinitialize as part of upgrading.
- An explicit upgrade request authorizes local edits only to root AGENTS.md and docs/RULES.md. Inspect the worktree and existing changes; never overwrite uncommitted user edits, stage other files, reset, clean, force-push or commit/push automatically. Compare local files and the new official files against the matching old official files for the same locale; replace only where there are no custom differences, otherwise use a three-way merge (Git merge facilities or equivalent section-by-section comparison).
- Preserve all user-customized rules, actual project property values, working language and existing constraints. For conflicts, ambiguous semantics or new rules requiring changes to user constraints, present the conflict and recommendation first; do not apply conflicting versions or advance markers without explicit approval. Validate both candidate files together in memory or safe temporary storage before updating both; on failure undo only your own writes, not user files.
- Upgrading does not reinitialize, rebuild maps, modify business code, README, About, LICENSE, project settings, initialization history, existing todo or design; do not migrate directories or create new structure beyond temporary storage. Any later structural alignment or business changes needed for new rules require a separate authorized task, not an implicit migration.
- Verify only the two rules files changed as intended, version/locale/references/completeness agree, and project properties and custom content remain. Update both version markers and provenance (exact target commit, no credentials); retain a traceable old baseline in Git history or a reviewable diff. Same version needs no change absent migration authorization; downgrades, same-version different source and locale migration require separate approval. Report old/new version, source commit, retained content, conflicts, checks and rollback method; leave local changes by default, commit/push only with separate explicit authorization.

## 2. Code map (code-map)

- `docs/code-map/INDEX.md`: single entry to real directories, important files and child indexes; group by actual areas without overlapping detailed coverage.
- `docs/code-map/<source-directory-relative-path>/INDEX.md`: detailed index of a real directory, retaining path hierarchy to avoid collisions. Create when it contains more than five files, is complex or changes frequently; do not mix unrelated directories.
- Every map index (entry, intermediate navigation and detail) has a 300-physical-line maximum. As the limit approaches, create child `INDEX.md` files by actual directory, responsibility or functional domain; use pages such as `part-01.md` if needed. Parents must link all direct children; every record remains discoverable from the entry. Split recursively with no fixed file-count or depth limit; never require reading all indexes at once.
- Declare child coverage and avoid duplicated detailed ownership; parent summaries and child links are not duplicates. At initial setup create both entry indexes and explicitly record an empty project or absence of flows without inventing structure.
- The code navigation index and detailed code index each have a 300-line maximum; split by responsibility/coverage, not arbitrary duplication.
- Every entry must include an actual file/directory path, a short specific natural-language responsibility, location within the module and necessary impact note. code navigation index can summarize directories; detailed code index lists actual files/subdirectories within its coverage. Keep actual coverage explicit; do not imply all files require a detailed code index record.
- Include links or paths to child maps. Use consistent parseable entries, e.g. a bullet with backticked repository-relative path, then responsibility and impact. Legacy formats may be retained; document parser conventions before automating.
- For files involving functional actions, APIs, data or state include related FLOW_ID references. Do not duplicate full flow chains in file maps.
- Mark high-impact files: shared styles/themes/templates/regions, routing/entry points, configuration, build/deploy, service interfaces, credential readers and third-party integration.
- New, deleted, moved, renamed or repurposed files require relevant map updates. Maps must reflect real files; never fabricate structures or fill maps with bare paths.
- Exclude dependencies, generated artifacts, temporary files and other documented out-of-scope items as appropriate. Empty placeholder directories are not business modules.
- Preserve actual project layout; do not create framework-style folders or move existing files merely to match an example. Explain reasons, affected files/build/deploy, index updates and verification; obtain approval for directory migration.

- Every in-scope real source file, configuration and other project file that needs navigation must be reachable as a specific file record from `code-map/INDEX.md`; directory summaries cannot substitute for required detail. Record exclusions and reasons; verify coverage, real paths and parent-child reachability during setup and subsequent changes. Never map index files within `docs/code-map/` or `docs/flow-map/` as business source or recursively map rules, design and task documents; brief references at the entry are sufficient.
- The agent must not unilaterally exclude real business source, runtime configuration or necessary scripts. A necessary exclusion requires explicit user approval or established project rules, with scope and reason recorded. Existing legitimate exclusions for dependencies, generated or temporary files remain; maps do not recursively index themselves.
- Parent indexes primarily navigate. Even below 300 lines, a directory with more than five files, complex structure or frequent changes must have a separate detailed child index. Do not combine unrelated modules to reduce file count.

### 2.1 Record format and splitting

- code navigation index and detailed code index must represent folders and files within their declared coverage; a bare directory tree is not a map.
- Describe each folder's functional category and each file's responsibility. Specify real impact, such as UI, interaction, API, state, data or build.
- code navigation index entries must include impact; detailed code index entries include relevant impact, mandatory for shared or high-impact files.
- For large or complex areas, split before reaching 300 lines if useful. Keep the single entry and add child navigation by real area; divide detailed indexes by actual subarea or responsibility, retaining reachability.
- Do not put code navigation index files directly in docs/; keep only rules and necessary entry files there; use designated map directories.
- Do not suggest or create conventional framework folders (e.g. src/, assets/, components/) merely by habit; use them only when real needs or the existing stack justify them.
- Format example only; never copy as real project maps:

```text
code navigation index:
- `app/` — application module (impact: application entry; see docs/code-map/app/INDEX.md)
- `config/settings.ext` — loads app configuration (impact: configuration)

detailed code index (covers app/):
- `app/action.ext` — operation entry (impact: operation behavior; FLOW_ID: ITEM_SAVE_001)
- `app/shared/` — reusable operation modules (impact: callers)
```

- Example paths, extensions and FLOW_ID are fictional; use actual paths and responsibilities.

- Migrate existing projects to new map directories only with user authorization. Preserve valid records, actual coverage and FLOW_IDs (including deprecated ones); sync links, checkers and related docs, verify completeness before removing old indexes. Do not migrate existing projects automatically because template names changed.

## 3. Flow map (flow-map)

- `docs/flow-map/INDEX.md`: single entry by real functional domain, recording scope, child indexes, major entry points and high-impact notes.
- `docs/flow-map/<functional-domain>/INDEX.md` and topic `.md` files within the domain: actual functional chains by domain and subdomain; each index is at most 300 lines.
- Use short meaningful domain path names; nest real subdomains as needed. Each level uses `INDEX.md` as its entry; details go in that domain's index or topic files. Follow section 2 for recursive splitting and the 300-line limit; never duplicate FLOW_ID definitions.
- Each flow has one unique stable definition of FLOW_ID (uppercase English plus number, e.g. ITEM_SAVE_001); references may repeat. Do not reuse deprecated IDs.
- Each flow records the following fields, using N/A or pending with reason where genuinely inapplicable/unknown: FLOW_ID, name, entry (page/command/event etc.), trigger, client file, client function/event, API/server entry, server core files, data impact, state changes, related FLOW_IDs, risk, verification, status.
- Applicable fields must describe actual behavior; plans are explicitly marked planned, never presented as implemented. Non-UI projects use their real entries, not invented frontend/backend fields.
- Before changing an action, route, command, form, link, popup, upload/download, authentication, save/delete, API, data, state, administration or other flow, inspect its map and linked flows; identify affected interfaces, dependencies and verification.
- Update affected code-map and flow-map indexes at every relevant level after changes to files, entry points, behavior, API, data/state, permissions, links or relationships. A purely local edit with no map change needs only confirmation, not pointless rewrites.
- For each functional change, check code navigation/detailed indexes, flow navigation/detailed indexes and related flows individually, even without a new file. Update records whenever actual content changes. If no update is needed, briefly record affected FLOW_IDs (including new/deprecated/none), relevant index paths, check results and necessary evidence in existing todo. Claims of synchronization alone do not constitute acceptance. Do not rewrite unchanged records or create duplicate documents.
- Preserve obsolete flow records with status deprecated, replacement FLOW_ID (or none), and reason. Historic paths may remain as historical references, not live dependencies.
- Do not treat a relationship map as the product or architecture specification.

- Every independent functional domain must have a corresponding detailed child index. Complex or independently changeable subfunctions, or those with distinct entry points or dependencies, must be further separated even below 300 lines. Keep the top entry to domain summaries, main entry points, risks and navigation rather than full chains. Every actual flow must be reachable from `flow-map/INDEX.md`; explicitly record an empty state if no functions exist.

### 3.1 Standard record format

- Every flow navigation index entry explicitly identifies domain, scope, detailed flow index, major entry points and high-impact notes.
- Put each detailed flow index field on its own line. State the risk level; give real actions and expected results for verification.
- Where applicable list actual data tables/storage objects and reads/writes; describe real state transitions. “Affects database” or “needs testing” alone is insufficient.
- References in file maps and related flows must resolve to actual definitions; repeated references are not duplicate definitions.
- Example schema only; mark inapplicable fields rather than inventing. Keep field names stable and parseable within the project.

```text
FLOW_ID: ITEM_SAVE_001
Name: Save item
Entry: actual page, command or event
Trigger: save action
Client file: actual path or N/A
Client function/event: actual function or event
API/server entry: actual entry or N/A
Server core files: actual paths or N/A
Data impact: actual objects and reads/writes
State changes: actual before/after state
Related flows: actual FLOW_IDs or none
Risk level: based on actual impact
Verification: execute action and check expected behavior, state and related flows
Status: actual status
```

- Retain the original FLOW_ID for deprecated records and separately state status, replacement ID (or none) and reason.
- New buttons, forms, links, page actions or other entry points require a flow assessment even if no file was added.

## 4. Code responsibility and file size

- Keep each source file cohesive, with a clear primary responsibility; avoid unrelated functions, high coupling, duplicated logic and hidden side effects.
- Prefer independent modules for complex or reusable components, actions, API handlers, state and data processing; simple controls can stay within their owning component. Do not split every button or ban all UI/logic co-location; follow framework conventions and actual separation of concerns.
- For AI-editable source, aim at ≤ 300 physical lines including comments and blanks. At 301–500 lines assess responsibility and whether splitting helps. Above 500 lines normally split by responsibility; a justified exception may be retained when the language/framework or coherent logic warrants it.
- Record justified exceptions and any stack-specific thresholds in project technical notes/configuration; keep checker settings consistent. Do not silently relax them.
- Never compress code, remove useful comments or mechanically cut files to meet a number. Preserve behavior and clear dependencies; avoid cyclic dependencies. Existing oversize files are not permission for unrelated refactoring.
- Generated output, vendor code and lockfiles are excluded from ordinary source-size limits; do not manually modify generated or third-party artifacts. If only an artifact is available, report the limitation and obtain explicit approval for a necessary exception.

- Keep only project entry points, stack/toolchain requirements, necessary configuration and conventional engineering files (README, LICENSE, AGENTS.md, manifests, locks, CI entry points) at the root. Put new classifiable files in appropriate directories by actual responsibility; never use the root as a temporary dump or relocate tool-required paths just to reduce root file count. Before moving existing files, check callers, build, runtime, deployment and external conventions; obtain necessary authorization, update references/maps and verify. Do not create directories without real use.

### 4.1 Responsibility assessment before editing

- Assess the target file's primary responsibility, unrelated functions, need for splitting and effects on other modules.
- For unrelated responsibilities, assess splitting by function or logical area; perform necessary restructuring only within authorization, not unrelated rewrites.
- Prefer separate modules for new independent complex functions; group related modules by real purpose. Never merge unrelated responsibilities merely to simplify an edit.
- After splitting, verify original calls, behavior and dependencies; check for duplicated functionality and hidden side effects.

## 5. Human-readable design and comments

- docs/design/README.md is the project knowledge entry; docs/design/product/README.md and docs/design/technical/README.md are category navigation. Generate after setup completion as real requirements emerge; no preset business modules.
- Product: goals, users/use cases, requirements, behavior, business rules, boundaries, decisions/reasons, acceptance and status. Research/competitor analysis is optional, not a prerequisite for every task.
- Technical: architecture, module responsibilities, reusable infrastructure, implementation principles, alternatives/trade-offs, interfaces, data, algorithms/formulas, constraints, exceptions, risks and verification as applicable.
- Independent domains use directories with README navigation; complex subdomains may nest; independent topics use files, simple details use sections. Aim for ≤ 300 lines per design document; split by topic, not mechanically.
- Use plain language and enough detail for a new human or agent to understand why and how, not just a list of paths. Link related design topics, real paths, FLOW_IDs and tests where useful; keep one current authoritative description per topic.
- Distinguish planned, in progress, implemented and deprecated; never fabricate details. New or materially changed functions require proportionate product and technical design before implementation; small fixes need only check and update affected design.
- Sync affected design when requirements, behavior, paths, decisions or implementation change. When code and design disagree, investigate; do not silently legitimize a bug or overwrite a requirement. Preserve decision history in Git, not duplicate “final/fixed” docs.
- Keep meaningful local comments near code (intent, contracts, parameters/returns, unusual decisions); update them with code. Use existing extractors for deterministic API/schema/reference docs when worthwhile. Do not manually duplicate extractable facts. Generated, fully reproducible docs may be ignored by Git if generation and source are documented; authoritative rationale, indexes and tasks remain tracked.
- Read only relevant knowledge documents in new sessions; do not dump the whole knowledge base.

- Design documents are current authoritative knowledge, not copies of maps. Record confirmed business and technical decisions and impacts where needed so new sessions do not silently change prior requirements.
- Generate actual project navigation and subdocuments as needed; never pre-create login, payments or any other business-specific module.

- During initialization, replace an unchanged template README.md with the actual project's introduction. Remove template promotion, language navigation and template setup instructions. Use only the confirmed project name and facts; if little is known, a title alone is enough. Do not invent features, stack, install commands or development status. Preserve user-customized README content. Keep relevant public documentation in sync when actual features, usage or installation change; do not force translations; change GitHub About only under section 1 initialization authorization or separate explicit authorization.

- Dedicated directories contain only their assigned content and necessary navigation/attachments: docs/design/product/ for product design, docs/design/technical/ for technical design, docs/code-map/ and docs/flow-map/ for their respective maps, docs/todo/ for real tasks and archives. Do not mix unrelated docs, production source, temporary logs, experimental scripts, build outputs or duplicate backups. Classify other lasting documentation under appropriate docs/ paths by actual purpose; do not pre-create unused directories.
- When retaining page HTML, UI samples, interactive prototypes, design drafts and attachments as development references, create docs/design/prototypes/ on demand and organize by topic. Mark as reference prototypes, isolate from production code, builds, routes and deployment; never treat as implemented functionality. Preserve useful long-term prototypes and provenance; do not delete user assets just because a task ended. Put real implementation in appropriate business directories.
- For disposable debugging scripts, temporary verification files, logs and intermediate outputs, prefer tool-provided temporary storage or create .tmp/ in the project on demand. Confirm safe isolation and Git ignore status first (e.g. root pattern /.tmp/ in local .git/info/exclude, or existing ignore settings); no commit, deployment, secrets or business dependency by default. At task completion clean only files you generated for this task and verified unnecessary, plus their empty directories; preserve other tasks' or user files. If uncertain, report; no recursive forced deletion. Classify reusable scripts, tests, configuration and evidence by real responsibility and index as needed; temporary storage must not evade maintenance.

## 6. todo and completion

- docs/todo/ holds open tasks; docs/todo/completed/ archives finished tasks. Create directories if missing; no other todo subdirectories. No fabricated tasks.
- Simple task: one Markdown file; medium: grouped phases; large: parent and child files with unique IDs across active and archive (e.g. 001, 002-01). Link parent/child by relative paths; avoid unbounded nesting.
- Before changes, resume relevant existing tasks, confirm actual progress and record goal, steps, dependencies and acceptance. Each checklist item uses one line with - [ ] or - [x]. Simple work stays simple.
- Tick immediately after completing and verifying the item; parent items only after all linked work passes. Keep blockers unchecked with reason; update when requirements change. Do not mark placeholders or untested claims complete.
- After required verification and index/design sync, archive completed tasks without overwriting or deleting history; fix parent/child links and related indexes. Check archive structure after moving.
- Track todo with code/maps/design in Git (public or private); push only when authorized. No secrets, private personal/business information or sensitive unfixed vulnerability details; review todo and Git history before any authorized public conversion. Never change visibility unilaterally.
- If commit/push is unavailable, retain local progress and report.

### 6.1 Task format example

- Before each development, edit or fix, check for an existing related task; continue it rather than duplicating IDs or lists.
- Execute in checklist/dependency order; medium tasks remain one file grouped by phase.
- Do not ignore docs/todo/ or archives in Git; do not delete task history without authorization.
- Format example only, not a preset task:

```text
Filename: 001-task-name.md
Goal: actual goal
Acceptance: verifiable expected result
- [ ] Implement the target function
- [ ] Verify behavior and regression risks
- [ ] Sync affected maps and design
- [ ] Complete applicable automated checks
```

- Large tasks use linked IDs such as 002-main-task.md and 002-01-subtask.md; do not tick the parent prematurely.

### 6.2 Git progress checkpoints and synchronization

- Save verified outcomes, not fixed-minute intervals: after each independent accepted task or independently reversible verified stage, preserve code, related maps, design and todo. Commit promptly when authorized; medium/large tasks get reversible commits at verified milestones, not only at project end. Without commit authorization retain local diff, report and request approval as needed; ordinary development requests do not automatically authorize commits.
- Stage only authorized task paths; inspect Git status, diffs, secrets and required checks. Do not mix user or other-task changes, commit unverified code as completed work, reset or force-push. Use truthful messages; retain unfinished todo, no false archive.
- With applicable one-time or standing push authorization, normally push after each such valid commit to the designated remote and branch. Before pushing verify destination, local/remote relationship, protection and applicable release policy. No force-push, unilateral default branch switch or bypass of review. Without authorization retain local progress and report, without blocking unrelated development.
- After push verify remote contains target commit. On failure/unknown result retain local commit, record reason and pending sync; at next authorized work recovery check actual state and safely retry, never duplicate synced pushes. Report divergence/protection/pause, never overwrite. Push, release and deployment are independent; when 13.2's push-triggered release is enabled, complete its closure.
- If push-triggered release is enabled, read 13.2 before pushing; check release authorization, version availability, release preparation and existing pending releases. If closure is already known to be impossible (missing authorization, user pause, known unavailable release prerequisites), do not push that release branch; retain local commit and report. If blocked only after push, recover per 13.2, never rewrite remote history. Stop affected releases on mismatched targets or concurrent version conflicts.
- If a linked release is pending for the same release branch, resolve it or report the blocker before another push; never stack pushes unilaterally. Routine successful remote verification may be recorded in the report; do not create repetitive commits just to record successful pushes/releases and trigger endless releases. Recover pending sync/release from existing todo, Git and actual remote state.
- Verify local task acceptance separately from remote synchronization/release. An authorized commit may contain an accepted task archive, but do not claim remote closure until verified; keep a recoverable task record and do not tick unverified remote items early.

## 7. Automated checks and tool lifecycle

- Prefer deterministic tools for mechanical checks; the agent interprets anomalies and verifies semantics. Reuse existing linters, tests, build tools and checkers first; create a project-specific script only for recurring checks with practical benefit. No prescribed runtime, script directory or tool dependency.
- Applicable checks: file sizes, index coverage/invalid paths/duplicate ownership, unique FLOW_ID definitions and valid references, local document links, todo ID/archive/checklist consistency, secret detection, diff scope, invalid/cyclic dependencies, syntax/types, tests/build. Optional checks in sections 9–13 follow project properties.
- Compare actual paths and declared coverage, not all filesystem files blindly; distinguish directory summaries from entries, references from definitions, and deprecated/historical links from live ones. Honor documented exclusions and justified exceptions. A reported difference is not proof of a bug or a mandate to restore/delete a file.
- Checkers default to report-only; no automatic fixes, deletion, broad scans by the agent, or secrets in output. Use concise actionable results; do not dump full source. AI investigates, updates the appropriate code/docs, and reruns affected checks.
- Validate new or changed checkers against known normal, abnormal and excluded cases (e.g. add/remove/rename with and without map updates, duplicate ID, valid repeated reference, deprecated flow, exempt file); compare expected and observed results. Document coverage, limitations and invocation; do not claim exhaustive correctness.
- Keep reusable scripts/tests/config tracked in Git and indexed; reuse rather than regenerate. Discover actual paths dynamically; do not hardcode business file lists unless a justified explicit allowlist. Centralize thresholds/exclusions where possible. When rules, formats, structure or stack change, assess and update scripts/config/tests. Remove obsolete tooling only after verifying no dependency; disposable one-off scripts may be removed.
- Trigger checks by changes/risk, not fixed time/count: local checks at logical milestones; necessary checks at task completion and before commit, reuse still-valid results; complete applicable validation before authorized release. Skip unrelated code checks for docs-only changes. Prefer incremental checks of changed files and affected dependencies; run full scans/tests when necessary, including baseline setup or global consistency. A tool traversing metadata is not an agent reading all source.
- Checks do not replace business acceptance, manual review or security judgment. If a required check cannot run, report exactly why and what remains unverified.

- Report observed differences and evidence; do not automatically restore deleted files, delete new files or change behavior before investigation.
- Make coverage, exceptions and results reviewable. A passing checker does not replace business tests, and reasonable exceptions do not justify unrelated restructuring.

- When adding files and at acceptance, verify directory responsibility, root necessity, prototype/production isolation, temporary-file ignore and safe cleanup, map coverage and rule-review records. Use programs where applicable to verify paths, references, Git diff and ignore state; the agent evaluates semantics and execution evidence that cannot be checked mechanically. Do not claim checks guarantee compliance.

- When maintaining/upgrading rules, trace each old and user-supplied original clause to its new location, recording preserved/equivalent/strengthened/weakened/omitted/intentional change and reason. Never weaken mandatory wording, drop conditions, defaults, exceptions or authorization boundaries through compression/translation; semantic changes need explicit maintainer approval. Verify corresponding clauses across five locales, traceability, actual diff and applicable tests before release. Audit records may live in upstream PR; no mandatory extra downstream file.
- Verify applicable section 4 sizing and responsibility rules, map synchronization evidence, and actual authorized commit/push/release results. For full compliance work inspect all editable source within authorized scope. Plans, checkboxes and claims are not substitutes for actual results.

## 8. Change boundaries and reporting

- Do not unilaterally rewrite whole pages, introduce frameworks/large dependencies, migrate layout, remove compatibility, alter existing selectors/fields/API paths, shared behavior, SEO/analytics/ads, project properties, generated artifacts or third-party directories. Explain reason, impact, verification and get necessary approval.
- Never hardcode real credentials, keys, tokens or passwords; keep production/private endpoints, debug information, sensitive balance/price/task IDs or temporary private URLs out of public frontends, docs and commits. Use safe configuration and access controls; do not expose secrets in logs.
- Mark shared styles/templates, interfaces, routing, permissions, data changes and build/deploy as high impact. Preserve existing behavior outside requested scope; do not overcomplicate simple tasks.
- Report changed files and purpose, shared/visual/interaction effects, API/data/SEO/build effects (if applicable), four-index and design synchronization, todo progress/archive, file-size exceptions/responsibility assessment, actual checks/results and remaining risks, project-property applicability, commit/push status. Do not claim checks not run.
- No unauthorized formal release, Git push, destructive cleanup or visibility change.

### 8.1 Completion report checklist

State each result; mark N/A where appropriate. Do not replace acceptance with “all done.”

- Changed files and purpose of each change.
- Shared style or shared area impact.
- Visual, mobile layout or interaction changes.
- API, data, permissions, SEO, build or deployment changes.
- code navigation index, detailed code index, flow navigation index, detailed flow index and related design synchronization.
- File responsibility, size checks and justified exceptions.
- Checks actually run, results and reasons for checks not run.
- todo completion, verification and archive status.
- Project properties and optional rule applicability.
- Remaining risks, manual review points and commit/push status.

## 9. Frontend and shared UI (when applicable)

- Identify source page, shared/private template, shared/private style/script, or generated output before editing. Shared styles, theme variables, layout, navigation/header/footer/sidebar, dialogs, forms, uploads, history, API configuration, language switches/cards/buttons and reusable areas have wider impact; mark and explain affected pages.
- Prefer page-private styles for local changes; shared styles only for semantically consistent reuse. Do not pollute shared styles for one page or alter selectors without checking script/template/external dependencies.
- Do not change shared DOM hierarchy, class/id/data-* attributes, field names, button meaning/target, compatibility or embed private content in shared templates without approval.
- Preserve visual style, mobile layout, dialogs, upload, history, API configuration, field names/parameters/submit paths, navigation and consistent behavior across existing languages; verify affected variants.
- New-tab navigation only for enabled areas that need the original page preserved. Ordinary navigation, login/register, anchors, tabs, dialogs and continuous flows keep existing behavior; no forced new tab for non-enabled areas. Use noopener for new tabs (e.g. rel="noopener"); preserve targets and language consistency. Not an SEO tactic.

- Before editing shared styles, explicitly assess multiple pages, mobile layout and shared interactions; first see whether private page styles suffice.
- detailed code index entries for shared areas must state the pages or areas they control.
- For new tabs use e.g. `<a target="_blank" rel="noopener">` or `window.open(url, '_blank', 'noopener')` where applicable; follow the stack and verify behavior.

## 10. SEO (when enabled)

- Public content intended for indexing: appropriate title, description, semantic H1, canonical, hreflang where language variants exist, sitemap, robots and suitable structured data. Verify access, crawlability, links and indexing scope.
- Internal systems, authenticated workspace, software UI and pure APIs normally do not need SEO. Do not add SEO config to non-target areas; normal accessibility/security/title semantics remain applicable.
- For publicly accessible pages not intended for indexing use noindex as appropriate; protect private data with authentication/access control. robots/noindex are not security.
- Do not change SEO fields, indexing strategy, analytics/ads without authorization. Explain affected pages/search representation and verification. Use automated URL/metadata checks where practical.

- Apply SEO only to enabled areas; verify mixed projects by area, rather than using authenticated-workspace indexing rules for public content.

## 11. Backend, build and interfaces (when applicable)

- Separate local administration, build tools, frontend and business backend responsibilities where present; separate unrelated build, UI, API, configuration, data processing and third-party integrations. Follow actual architecture; do not force extra layers.
- Apply section 4 to large modules; protect contracts, data/state and permissions. Verify relevant API paths, parameters and response structures, migrations and builds; do not expose sensitive data.
- Use actual source and build processes; do not edit vendor/generated outputs by default.

- Check real configuration, build, preview and deployment dependencies. Do not migrate existing code just to match framework layout.
- Do not hardcode actual balances, prices, task IDs, temporary image URLs, interface credentials or other runtime/sensitive values in public content or commits; use the correct data source.

## 12. Public GitHub README localization (only when enabled)

- Public README localization is independent of working language. When enabled, default to five complete languages: README.md (Simplified Chinese source), README.en.md, README.zh-TW.md, README.es.md, README.ja.md. Follow any explicitly agreed alternative languages/base; do not duplicate the base. Preserve existing naming and confirmed languages.
- Keep navigation order and relative links consistent, mark current language, sync feature/install/use/config/security content from the chosen base, check links and missing translations. Do not change software UI languages merely because README is translated.
- AI Coding Rules upstream always maintains five complete translations. Derived projects follow the five-language default or explicitly agreed languages only when localization is enabled; otherwise no mandatory translations.

- For the template's five-language convention, default order is 简体中文 · English · 繁體中文 · Español · 日本語; other projects may adjust for agreed languages.
- Center the language navigation at the top of each version, bold the current language, use clickable relative links for others, and support mutual switching.
- Update the agreed base first, then sync enabled translations; the agreed base governs discrepancies.

## 13. Release and automatic updates (only when enabled and authorized)

- Formal software releases use SemVer and vX.Y.Z tags. With one-time or valid standing release authorization, default to GitHub Actions automated testing, building, packaging, checking and publishing installers. A normal commit is not a release action or extra authorization; follow the authorized policy in 13.2.
- If CI quota/service is unavailable, automatically attempt available equivalent native local, Docker or other suitable environments at the same test/build/package/check standards. After local validation upload artifacts to GitHub Releases as authorized; report concrete blockers if impossible, never lower standards or fabricate success. Create/push formal tags only with release approval.
- Build only supported OS/CPU combinations. Put installers in Release Assets, not Git source history. Release notes cover features, fixes, improvements, downloads, install/update and security; provide direct real asset links categorized by supported OS/architecture and installer/portable formats, with recommended versions when applicable.
- When public release localization is enabled, prepare localized notes under docs/releases/vX.Y.Z/ before tagging, link to the same tag and back to official release; use ordinary links, not unsupported native language switching or custom JS.
- Generate/upload SHA256SUMS.txt; verify version, tag, names, checksums, links and actual test/build/release. No false success; protect signing keys/tokens, avoid changing visibility, account for private download authorization and CI permissions/costs; never embed private tokens in client.
- Automatic update, if enabled, uses appropriate stack and trusted release source, verifies signatures and integrity, distinguishes package signing from OS code signing, preserves old version on failure and protects user data/config/credentials. No fake signing claims.
- Websites, servers, libraries and other projects without installer/update needs skip these clauses.

### 13.1 Release notes and download acceptance

- With installer releases enabled and authorized, default to GitHub Actions; if quota or service fails, attempt available equivalent local builds, never abandon or reduce checks merely because CI failed.
- When release notes localization is enabled, default to Simplified Chinese and four other languages; top navigation matches README. Follow an explicitly agreed base or languages. Prepare and commit all translations before tagging; verify same-tag links.
- Categorize actual assets: Windows by architecture and installer/portable; macOS by supported Universal, Apple Silicon, Intel; Linux by supported architecture and package format.
- When download artifacts exist, clearly mark common and recommended versions, link directly to real current-version attachments, never rely solely on Assets. If no recommendation is possible, state that truthfully.
- Never invent platforms, installers, download links, signatures or test results.
- Use a trusted release source for updates (normally GitHub Releases for GitHub projects); preserve the old version on failure and protect user data, configuration and credentials.

### 13.2 Release authorization, version increments and push-triggered releases

- Manual release is default. Execute release after every designated release-branch push only if user explicitly enables the policy and grants applicable release authorization. Usually main; record actual branch. Standing release authorization is limited to explicit repository/branch/actions/conditions, revocable, and does not authorize push. Otherwise follow separately authorized release tasks.
- When linked policy is enabled, every authorized push to the designated release branch (fixes, UI adjustments, new features, etc.) must be followed immediately by formal release after acceptance; do not normally finish with pushed code but an old version. Before push determine version/plan and prepare applicable version files and localized notes. After push verify target commit and cloud CI (equivalent local verification if unavailable), tag, publish and validate as authorized; no premature success. Non-installer projects release real applicable source/docs versions without inventing assets.
- Increment SemVer from actual highest published stable version and all changes: compatible fixes, UI adjustments/optimizations without new functionality increment Z; compatible user-visible new features increment Y and reset Z; incompatible APIs or breaking major changes increment X and reset Y/Z. Mixed changes take highest level; never reuse/overwrite existing versions. Standing authorization covers patch/minor without repeated version/release confirmation; major, breaking changes (data migration, incompatible protocols, removal), unclear authorization or user pause require confirmation. The rules template itself may retain existing vX.Y tags; do not force installer conventions on docs templates.
- Report actual version, tagged commit, release link, applicable assets/SHA256, CI or equivalent local validation, real signing status and remote verification. If no signing key, state unsigned truthfully; never bypass required signature checks or claim signed. For release failure/network/unknown result report 'pushed, release blocked' where applicable, target commit/version/reason, record pending release in existing todo. On next authorized work recovery verify actual tag, Release and artifacts and safely complete pending release if still authorized; no duplicate publication or moving published tags. Stop on revocation or unknown remote changes.
