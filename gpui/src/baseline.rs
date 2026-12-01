use crate::core::Graph;
use crate::diagnostics::{
    Diagnostic, extract_frontmatter_description, extract_frontmatter_field, trigger_terms,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlowBaseline {
    pub frontmatter_tokens: usize,
    pub body_tokens: usize,
    pub total_tokens: usize,
    pub ref_tokens: usize,
    pub ref_files: usize,
    pub stage_count: usize,
    pub stages: HashMap<String, usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Baseline {
    pub root: String,
    pub flows: HashMap<String, FlowBaseline>,
    pub diagnostics_count: usize,
    pub errors_count: usize,
    pub warnings_count: usize,
}

impl Baseline {
    pub fn capture(graph: &Graph, diagnostics: &[Diagnostic]) -> Self {
        let mut flows = HashMap::new();
        for f in &graph.flows {
            let stages = f
                .stages
                .iter()
                .map(|s| (s.title.clone(), s.tokens))
                .collect();
            flows.insert(
                f.source.clone(),
                FlowBaseline {
                    frontmatter_tokens: f.frontmatter_tokens,
                    body_tokens: f.body_tokens,
                    total_tokens: f.total_tokens,
                    ref_tokens: f.ref_tokens,
                    ref_files: f.ref_files,
                    stage_count: f.stages.len(),
                    stages,
                },
            );
        }
        let (errors_count, warnings_count, _) = crate::diagnostics::counts(diagnostics);
        Self {
            root: graph.root.clone(),
            flows,
            diagnostics_count: diagnostics.len(),
            errors_count,
            warnings_count,
        }
    }

    pub fn has_changes(&self, graph: &Graph, diagnostics: &[Diagnostic]) -> bool {
        if self.diagnostics_count != diagnostics.len() || self.flows.len() != graph.flows.len() {
            return true;
        }
        for f in &graph.flows {
            let Some(b) = self.flows.get(&f.source) else {
                return true;
            };
            if b.total_tokens != f.total_tokens
                || b.frontmatter_tokens != f.frontmatter_tokens
                || b.body_tokens != f.body_tokens
                || b.ref_tokens != f.ref_tokens
                || b.ref_files != f.ref_files
            {
                return true;
            }
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteHit {
    pub source: String,
    pub title: String,
    pub score: isize,
    pub confidence_pct: usize,
    pub pos_hits: Vec<String>,
    pub neg_hits: Vec<String>,
}

fn split_positive_negative(desc: &str) -> (String, String) {
    let mut pos = Vec::new();
    let mut neg = Vec::new();
    let neg_markers = [
        "不负责",
        "不要用于",
        "不适用于",
        "请改用",
        "do not use",
        "don't use",
        "not for",
        "not responsible",
        "instead use",
    ];
    for clause in desc.split(['。', '；', ';', '\n']) {
        let lower = clause.to_ascii_lowercase();
        if neg_markers.iter().any(|m| lower.contains(m)) {
            neg.push(clause);
        } else {
            pos.push(clause);
        }
    }
    (pos.join(" "), neg.join(" "))
}

pub fn rank_skills(graph: &Graph, query: &str) -> Vec<RouteHit> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let q_terms = trigger_terms(trimmed);
    let q_lower = trimmed.to_ascii_lowercase();
    let root_path = std::path::Path::new(&graph.root);
    let entries: Vec<_> = graph.flows.iter().filter(|f| f.entry).collect();
    let mut hits = Vec::new();

    for flow in entries {
        let desc = crate::core::read_document(root_path, &flow.source)
            .map(|doc| extract_frontmatter_description(&doc.content))
            .unwrap_or_default();
        let purpose = flow
            .meaning
            .purpose
            .as_ref()
            .map_or("", |p| p.text.as_str());
        let condition = flow
            .meaning
            .condition
            .as_ref()
            .map_or("", |c| c.text.as_str());
        let (pos_desc, neg_desc) = split_positive_negative(&desc);
        let pos_corpus = format!("{} {} {} {}", flow.title, pos_desc, purpose, condition);
        let pos_set = trigger_terms(&pos_corpus);
        let neg_set = trigger_terms(&neg_desc);
        let title_set = trigger_terms(&flow.title);

        let mut pos_hits: Vec<String> = q_terms
            .iter()
            .filter(|t| pos_set.contains(*t))
            .cloned()
            .collect();
        pos_hits.sort();

        let mut neg_hits: Vec<String> = q_terms
            .iter()
            .filter(|t| neg_set.contains(*t))
            .cloned()
            .collect();
        neg_hits.sort();

        let mut score: isize = 0;
        for t in &pos_hits {
            score += if t.is_ascii() { 14 } else { 10 };
            if title_set.contains(t) {
                score += 8;
            }
        }
        for t in &neg_hits {
            score -= if t.is_ascii() { 18 } else { 14 };
        }

        let skill_dir = flow
            .source
            .split('/')
            .next()
            .unwrap_or(&flow.source)
            .to_ascii_lowercase();
        if !skill_dir.is_empty() && skill_dir != "skill.md" && q_lower.contains(&skill_dir) {
            score += 35;
            if !pos_hits.contains(&skill_dir) {
                pos_hits.insert(0, skill_dir);
            }
        }

        if !pos_hits.is_empty() || !neg_hits.is_empty() {
            let denom = (q_terms.len().max(1) as isize * 12).max(12);
            let confidence_pct = ((score.max(0) * 100) / denom).clamp(0, 99) as usize;
            hits.push(RouteHit {
                source: flow.source.clone(),
                title: flow.title.clone(),
                score,
                confidence_pct,
                pos_hits,
                neg_hits,
            });
        }
    }

    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.pos_hits.len().cmp(&a.pos_hits.len()))
            .then_with(|| a.source.cmp(&b.source))
    });
    hits
}

pub fn routing_pi_prompt(query: &str, hits: &[RouteHit]) -> String {
    if hits.len() >= 2 {
        let a = &hits[0];
        let b = &hits[1];
        format!(
            "For user prompt \"{query}\", the Skill router found close/ambiguous candidates: 1) `{}` (`{}`, score {}, matched [{}], excluded [{}]) vs 2) `{}` (`{}`, score {}, matched [{}], excluded [{}]). Inspect both skills' YAML frontmatter `description` fields and sharpen their positive triggers ('当...时使用' / 'Use when...') and negative boundaries ('不负责...走 xxx' / 'Do not use for...') so this prompt routes unambiguously to the right skill.",
            a.title,
            a.source,
            a.score,
            a.pos_hits.iter().take(6).cloned().collect::<Vec<_>>().join(", "),
            a.neg_hits.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
            b.title,
            b.source,
            b.score,
            b.pos_hits.iter().take(6).cloned().collect::<Vec<_>>().join(", "),
            b.neg_hits.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
        )
    } else if let Some(a) = hits.first() {
        format!(
            "For user prompt \"{query}\", Skill `{}` (`{}`) scored {} (matched [{}], negative hits [{}]). Review `{}` YAML frontmatter `description` to ensure its trigger keywords and negative exclusions accurately cover this intent.",
            a.title,
            a.source,
            a.score,
            a.pos_hits.iter().take(6).cloned().collect::<Vec<_>>().join(", "),
            a.neg_hits.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
            a.source
        )
    } else {
        format!(
            "User prompt \"{query}\" did not strongly match any entry `SKILL.md` in this workspace. Inspect the workspace skills' YAML frontmatter `description` fields and add appropriate trigger keywords to the skill responsible for this request."
        )
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TraceProfile {
    pub total_runs: usize,
    pub path_hits: HashMap<String, usize>,
}

const PROFILE_FILE: &str = ".skill-studio-profile.json";

impl TraceProfile {
    pub fn load(root: &Path) -> Self {
        let path = root.join(PROFILE_FILE);
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn record_run(&mut self, paths: &HashSet<String>, root: &Path) {
        if paths.is_empty() {
            return;
        }
        self.total_runs = self.total_runs.saturating_add(1);
        for p in paths {
            *self.path_hits.entry(p.clone()).or_insert(0) += 1;
        }
        if !root.as_os_str().is_empty() {
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(root.join(PROFILE_FILE), json);
            }
        }
    }

    pub fn clear(&mut self, root: &Path) {
        self.total_runs = 0;
        self.path_hits.clear();
        if !root.as_os_str().is_empty() {
            let _ = std::fs::remove_file(root.join(PROFILE_FILE));
        }
    }

    pub fn hit_rate(&self, path: &str) -> Option<(usize, usize, usize)> {
        if self.total_runs == 0 {
            return None;
        }
        let hits = self.path_hits.get(path).copied().unwrap_or(0);
        let pct = ((hits as f32 / self.total_runs as f32) * 100.).round() as usize;
        Some((hits, self.total_runs, pct))
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvalCase {
    pub id: String,
    pub skill: String,
    pub prompt: String,
    pub must_read: Vec<String>,
    pub forbid_read: Vec<String>,
    pub max_tokens: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvalStatus {
    Passed,
    Failed,
    Inconclusive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalVerdict {
    pub status: EvalStatus,
    pub passed: bool,
    pub reason: String,
    pub missing_reads: Vec<String>,
    pub forbidden_reads: Vec<String>,
    pub token_exceeded: bool,
    pub observed_tokens: u64,
    pub tool_failed: bool,
}

const EVAL_FILE: &str = ".skill-studio-eval.json";

impl EvalCase {
    pub fn evaluate_outcome(
        &self,
        observed_paths: &HashSet<String>,
        observed_tokens: u64,
        tool_failed: bool,
        inconclusive_reason: Option<&str>,
    ) -> EvalVerdict {
        if let Some(reason) = inconclusive_reason {
            return EvalVerdict {
                status: EvalStatus::Inconclusive,
                passed: false,
                reason: reason.to_string(),
                missing_reads: Vec::new(),
                forbidden_reads: Vec::new(),
                token_exceeded: false,
                observed_tokens,
                tool_failed,
            };
        }
        let missing_reads: Vec<String> = self
            .must_read
            .iter()
            .filter(|req| !observed_paths.contains(*req))
            .cloned()
            .collect();
        let forbidden_reads: Vec<String> = self
            .forbid_read
            .iter()
            .filter(|bad| observed_paths.contains(*bad))
            .cloned()
            .collect();
        let token_exceeded = self.max_tokens > 0 && observed_tokens > self.max_tokens as u64;
        let passed = missing_reads.is_empty()
            && forbidden_reads.is_empty()
            && !token_exceeded
            && !tool_failed;
        let reason = if passed {
            format!("{} tok", observed_tokens)
        } else if !missing_reads.is_empty() {
            format!("missing reads: [{}]", missing_reads.join(", "))
        } else if !forbidden_reads.is_empty() {
            format!("forbidden reads: [{}]", forbidden_reads.join(", "))
        } else if token_exceeded {
            format!("tokens {} > {}", observed_tokens, self.max_tokens)
        } else {
            "tool execution failed".to_string()
        };
        EvalVerdict {
            status: if passed {
                EvalStatus::Passed
            } else {
                EvalStatus::Failed
            },
            passed,
            reason,
            missing_reads,
            forbidden_reads,
            token_exceeded,
            observed_tokens,
            tool_failed,
        }
    }

    #[cfg(test)]
    pub fn evaluate(
        &self,
        observed_paths: &HashSet<String>,
        observed_tokens: u64,
        tool_failed: bool,
    ) -> EvalVerdict {
        self.evaluate_outcome(observed_paths, observed_tokens, tool_failed, None)
    }
}

pub fn load_eval_suite(root: &Path) -> Vec<EvalCase> {
    std::fs::read_to_string(root.join(EVAL_FILE))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_eval_suite(root: &Path, cases: &[EvalCase]) {
    if !root.as_os_str().is_empty() {
        if let Ok(json) = serde_json::to_string_pretty(cases) {
            let _ = std::fs::write(root.join(EVAL_FILE), json);
        }
    }
}

pub fn generate_default_eval_case(graph: &Graph, skill_source: &str) -> Option<EvalCase> {
    let flow = graph.flows.iter().find(|f| f.source == skill_source)?;
    let mut must_read = Vec::new();
    let mut first_stage_title = String::new();
    for stage in &flow.stages {
        for call in &stage.calls {
            if !call.target.starts_with("cli:")
                && !call.target.starts_with("mcp:")
                && !call.target.starts_with("missing:")
            {
                if must_read.is_empty() {
                    must_read.push(call.target.clone());
                    first_stage_title = stage.title.clone();
                }
            }
        }
    }
    let prompt = format!(
        "Read `{}` and follow its instructions to handle a realistic `{}` request. Do not modify any files.",
        flow.source,
        if first_stage_title.is_empty() {
            flow.title.as_str()
        } else {
            first_stage_title.as_str()
        }
    );
    Some(EvalCase {
        id: format!("eval-{}-{}", flow.title, flow.stages.len()),
        skill: flow.source.clone(),
        prompt,
        must_read,
        forbid_read: Vec::new(),
        max_tokens: 25_000,
    })
}

pub fn build_available_skills_xml(graph: &Graph) -> (String, usize, usize) {
    let root = Path::new(&graph.root);
    let mut lines = vec!["<available_skills>".to_string()];
    let mut valid_count = 0usize;
    for flow in graph.flows.iter().filter(|f| f.entry) {
        let full_path = root.join(&flow.source);
        let content = std::fs::read_to_string(&full_path).unwrap_or_default();
        let name = extract_frontmatter_field(&content, "name");
        let desc = extract_frontmatter_description(&content);
        let status_comment = if name.trim().is_empty() || desc.trim().is_empty() {
            " <!-- ⚠ MISSING YAML NAME OR DESCRIPTION: WILL BE SKIPPED BY AGENT -->"
        } else {
            valid_count += 1;
            ""
        };
        let display_name = if name.trim().is_empty() {
            flow.title.clone()
        } else {
            name
        };
        lines.push(format!("  <skill>{status_comment}"));
        lines.push(format!("    <name>{display_name}</name>"));
        lines.push(format!("    <description>{desc}</description>"));
        lines.push(format!(
            "    <location>{}</location>",
            full_path.display()
        ));
        lines.push("  </skill>".to_string());
    }
    lines.push("</available_skills>".to_string());
    let xml = lines.join("\n");
    let tokens = crate::core::estimate_tokens(&xml);
    (xml, tokens, valid_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_tracks_token_and_diagnostic_deltas() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("SKILL.md"),
            "---\nname: demo\ndescription: 初始描述\n---\n# Demo\n\n触发条件：测试。\n\n## 第一节\n\n这是一段正文内容。\n",
        )
        .unwrap();
        let g1 = crate::core::open_workspace(dir.path()).unwrap();
        let d1 = crate::diagnostics::check(&g1);
        let base = Baseline::capture(&g1, &d1);
        assert!(!base.has_changes(&g1, &d1));

        std::fs::write(
            dir.path().join("SKILL.md"),
            "---\nname: demo\ndescription: 初始描述\n---\n# Demo\n\n触发条件：测试。\n\n## 第一节\n\n这是一段大幅扩充后的正文内容，增加了很多字符以改变 Token 预算。\n",
        )
        .unwrap();
        let g2 = crate::core::open_workspace(dir.path()).unwrap();
        let d2 = crate::diagnostics::check(&g2);
        assert!(base.has_changes(&g2, &d2));
        let fb = base.flows.get("SKILL.md").unwrap();
        assert!(g2.flows[0].total_tokens > fb.total_tokens);
    }

    #[test]
    fn router_sandbox_rewards_positive_and_penalizes_negative_clauses() {
        let dir = tempfile::tempdir().unwrap();
        let drive = dir.path().join("lark-drive");
        let doc = dir.path().join("lark-doc");
        std::fs::create_dir_all(&drive).unwrap();
        std::fs::create_dir_all(&doc).unwrap();
        std::fs::write(
            drive.join("SKILL.md"),
            "---\nname: lark-drive\ndescription: 飞书云空间：管理云盘文件上传下载和本地 Markdown 导入。不负责：飞书文档内容编辑（走 lark-doc）。\n---\n# 飞书云盘\n\n触发条件：上传或导入文件。\n",
        )
        .unwrap();
        std::fs::write(
            doc.join("SKILL.md"),
            "---\nname: lark-doc\ndescription: 飞书云文档：读取和飞书文档内容编辑。不负责：云盘文件上传导入（走 lark-drive）。\n---\n# 飞书云文档\n\n触发条件：编辑文档。\n",
        )
        .unwrap();
        let graph = crate::core::open_workspace(dir.path()).unwrap();
        let hits = rank_skills(&graph, "帮我进行飞书文档内容编辑");
        assert!(hits.len() >= 2);
        assert_eq!(hits[0].source, "lark-doc/SKILL.md");
        assert!(hits[0].score > hits[1].score);
        assert!(!hits[1].neg_hits.is_empty());
    }

    #[test]
    fn trace_profile_and_eval_case_verdict_work_as_expected() {
        let dir = tempfile::tempdir().unwrap();
        let mut profile = TraceProfile::load(dir.path());
        assert_eq!(profile.total_runs, 0);
        let mut run1 = HashSet::new();
        run1.insert("SKILL.md".to_string());
        run1.insert("references/api.md".to_string());
        profile.record_run(&run1, dir.path());
        let mut run2 = HashSet::new();
        run2.insert("SKILL.md".to_string());
        profile.record_run(&run2, dir.path());

        let reloaded = TraceProfile::load(dir.path());
        assert_eq!(reloaded.total_runs, 2);
        assert_eq!(reloaded.hit_rate("references/api.md"), Some((1, 2, 50)));
        assert_eq!(reloaded.hit_rate("references/unused.md"), Some((0, 2, 0)));

        let case = EvalCase {
            id: "t1".into(),
            skill: "SKILL.md".into(),
            prompt: "test".into(),
            must_read: vec!["references/api.md".into()],
            forbid_read: vec!["references/legacy.md".into()],
            max_tokens: 10_000,
        };
        let v_pass = case.evaluate(&run1, 4_200, false);
        assert!(v_pass.passed);
        let v_fail = case.evaluate(&run2, 12_500, false);
        assert!(!v_fail.passed);
        assert_eq!(v_fail.status, EvalStatus::Failed);
        assert_eq!(v_fail.missing_reads, vec!["references/api.md".to_string()]);
        assert!(v_fail.token_exceeded);

        let v_inc = case.evaluate_outcome(&run2, 0, false, Some("session aborted before settling"));
        assert!(!v_inc.passed);
        assert_eq!(v_inc.status, EvalStatus::Inconclusive);
    }
}
