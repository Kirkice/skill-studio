use super::{controls::*, theme::*,icons::{icon,Icon}};
use crate::{layout, role, Studio};
use gpui::*;
use super::theme::rgb;
use std::collections::{HashMap, HashSet};
use crate::core::Graph;
mod minimap;
mod visual;
actions!(graph_keys,[UndoGraphMove]);
pub(crate) fn bind_keys(cx:&mut App){
    let key=if cfg!(target_os="macos"){"cmd-z"}else{"ctrl-z"};
    cx.bind_keys([KeyBinding::new(key,UndoGraphMove,Some("ReferenceGraph"))]);
}
pub(crate) mod flow;
use std::{cell::Cell, rc::Rc};

impl Studio {
    pub(super) fn refresh_graph(&mut self,w:&mut Window,cx:&mut Context<Self>){self.pi_trace.update(cx,|trace,cx|trace.clear_graph_highlights(cx));self.refresh(w,cx);}
    pub(super) fn graph_view(&mut self, visible:&HashSet<String>,cx:&mut Context<Self>)->Div {
        let mut panel=div().size_full().min_w(px(0.)).overflow_hidden().bg(rgb(CANVAS)).flex().flex_col();
        let Some(graph)=&self.graph else {
            return panel.child(bar().child(caption(crate::i18n::text("Reference graph")))).child(div().flex_1().flex().flex_col().items_center().justify_center().gap(px(16.))
                .child(icon(Icon::Graph).size(px(44.)).text_color(rgb(ACCENT)))
                .child(div().text_size(px(21.)).font_weight(FontWeight::SEMIBOLD).child(crate::i18n::text("Start with a workspace")))
                .child(div().text_color(rgb(MUTED)).child(crate::i18n::text("Explore references between Skills, documents and scripts.")))
                .child(primary_icon("welcome-open",Icon::FolderOpen,"Open workspace").h(px(34.)).on_click(cx.listener(|this,_,w,cx|this.open(w,cx)))));
        };

        if self.graph_canvas.is_none(){let owner=cx.entity().downgrade();self.graph_canvas=Some(cx.new(|cx|GraphCanvas::new(owner,cx.focus_handle())));}
        let entity=self.graph_canvas.as_ref().unwrap().clone();
        entity.update(cx,|canvas,cx|canvas.sync(self.graph_revision,graph,visible,&self.positions,&self.roles,self.selected.as_deref(),self.zoom,cx));
        let git=self.git.files.clone();
        entity.update(cx,|canvas,cx|{if !super::git_changes::same_snapshot(&canvas.git,&git){canvas.git=git.clone();cx.notify();}});
        let link_count=entity.read(cx).references.len();
        if self.flow_canvas.is_none(){let owner=cx.entity().downgrade();self.flow_canvas=Some(cx.new(|_|flow::FlowCanvas::new(owner)));}
        let flow_entity=self.flow_canvas.as_ref().unwrap().clone();
        let paths=self.pi_trace.read(cx).paths();
        let stages=self.pi_trace.read(cx).graph_stages();
        let metrics=self.pi_trace.read(cx).metric_labels();
        let failed=self.pi_trace.read(cx).has_tool_failure();
        let base_snap=self.baseline.clone();
        let prof_snap=self.trace_profile.clone();
        let verdicts_snap=self.eval_verdicts.clone();
        flow_entity.update(cx,|canvas,cx|{canvas.sync(self.graph_revision,graph,cx);canvas.set_trace(paths,stages,metrics,failed,cx);canvas.set_git(git,cx);canvas.set_baseline(base_snap,cx);canvas.set_profile(prof_snap,verdicts_snap,cx);});
        let diag_delta=self.baseline.as_ref().and_then(|b|{
            let diff=self.diagnostics.len() as isize-b.diagnostics_count as isize;
            if diff==0{None}else{Some((if diff>0{format!("+{diff} issues")}else{format!("{diff} issues")},if diff<0{0x42b883u32}else{0xe5a54bu32}))}
        });
        let base_changed=self.baseline.as_ref().is_some_and(|b|b.has_changes(graph,&self.diagnostics));
        let prof_runs=self.trace_profile.total_runs;
        let mut mode_switch=div().flex().items_center().gap(px(2.)).p(px(2.)).bg(rgb(BG)).rounded(px(6.)).border_1().border_color(rgb(BORDER));
        mode_switch=mode_switch
            .child(icon_label("flow-view",Icon::Branch,crate::i18n::text("Context Budget Map"),self.flow_mode,true).h(px(28.)).px(px(10.)).on_click(cx.listener(|this,_,_,cx|{this.flow_mode=true;cx.notify();})))
            .child(icon_label("references-view",Icon::Link,crate::i18n::text("Reference graph"),!self.flow_mode,true).h(px(28.)).px(px(10.)).on_click(cx.listener(|this,_,_,cx|{this.flow_mode=false;cx.notify();})));
        let mut header_bar=bar().h(px(42.)).bg(rgb(PANEL)).child(mode_switch)
            .child(div().text_size(px(12.)).text_color(rgb(MUTED)).child(if self.flow_mode{crate::i18n::text("Sections · token heat").into()}else{format!("{} nodes · {link_count} links",visible.len())}));
        if !self.flow_mode{
            let mut scopes=div().flex().gap(px(2.)).p(px(2.)).bg(rgb(BG)).rounded(px(6.));
            for (i,(scope,glyph,hint)) in [(crate::filter::Scope::Direct,Icon::ArrowRight,"Direct Skill references"),(crate::filter::Scope::Recursive,Icon::Branch,"Recursive Skill references"),(crate::filter::Scope::All,Icon::Layers,"All files")].into_iter().enumerate(){
                scopes=scopes.child(icon_button(("scope",i),glyph,hint,self.scope==scope,true).h(px(26.)).on_click(cx.listener(move|this,_,_,cx|{this.scope=scope;this.focus=false;cx.notify();})));
            }
            header_bar=header_bar.child(separator()).child(scopes)
                .child(icon_button("focus-selection",Icon::Focus,if self.focus{"Clear focus"}else{"Focus selected file and its references"},self.focus,self.selected.is_some()).on_click(cx.listener(|this,_,_,cx|{if this.selected.is_some(){this.focus=!this.focus;cx.notify();}})))
                .child(icon_button("missing-toggle",Icon::BrokenLink,if self.show_missing{"Hide broken references"}else{"Show broken references"},self.show_missing,true).on_click(cx.listener(|this,_,_,cx|{this.show_missing=!this.show_missing;cx.notify();})))
                .child(icon_button("layout-reset",Icon::Layout,"Reset to automatic layout",false,true).on_click(cx.listener(|this,_,_,cx|this.reset_layout(cx))));
        }
        header_bar=header_bar.child(div().flex_1())
            .children((prof_runs>0).then(||div().id("graph-profile-runs").h(px(26.)).px(px(8.)).rounded(px(999.)).bg(visual::tint(0x62c7c7,0.14)).border_1().border_color(visual::tint(0x62c7c7,0.34)).font_family(MONO_FONT).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(0x62c7c7)).flex().items_center().cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(0x62c7c7,0.24)).border_color(rgb(0x62c7c7))).child(format!("📊 {prof_runs} runs ×"))
                .on_click(cx.listener(|this,_,_,cx|this.clear_trace_profile(cx)))))
            .children(diag_delta.map(|(label,color)|div().h(px(26.)).px(px(8.)).rounded(px(999.)).bg(visual::tint(color,0.14)).border_1().border_color(visual::tint(color,0.34)).font_family(MONO_FONT).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).flex().items_center().child(format!("BASE {label}"))))
            .child(icon_label("graph-xml-copy",Icon::Code,crate::i18n::text("📋 <skills> XML"),false,true).h(px(28.)).px(px(9.)).on_click(cx.listener(|this,_,_,cx|this.copy_system_prompt_xml(cx))))
            .child(icon_label("graph-router-toggle",Icon::Search,crate::i18n::text("🎯 Router"),self.router_open,true).h(px(28.)).px(px(9.)).on_click(cx.listener(|this,_,w,cx|this.toggle_router(w,cx))))
            .child(icon_label("graph-baseline-reset",Icon::Check,if base_changed{crate::i18n::text("📷 Reset Base*")}else{crate::i18n::text("📷 Base")},base_changed,true).h(px(28.)).px(px(9.)).on_click(cx.listener(|this,_,_,cx|this.reset_baseline(cx))))
            .child(icon_button("graph-git-diff",Icon::Diff,if self.git.enabled{"Hide Git Diff · HEAD"}else{"Show Git Diff · HEAD"},self.git.enabled,true).on_click(cx.listener(|this,_,_,cx|{this.git.enabled=!this.git.enabled;cx.notify();})))
            .child(icon_button("graph-refresh",Icon::Refresh,"Refresh workspace index and clear Debug highlights",false,true).on_click(cx.listener(|this,_,w,cx|this.refresh_graph(w,cx))));
        panel=panel.child(header_bar);
        if self.router_open{
            let q=self.router_query.read(cx).value().to_string();
            let hits=crate::baseline::rank_skills(graph,&q);
            let ambiguous=hits.len()>=2&&hits[0].score>0&&(hits[0].score-hits[1].score).abs()<=18;
            let mut results=div().id("router-sandbox-results").flex_1().min_w(px(0.)).flex().items_center().gap(px(6.)).overflow_x_scroll();
            if q.trim().is_empty(){
                results=results.child(div().text_size(px(11.5)).text_color(rgb(MUTED)).child(crate::i18n::text("Type a realistic user request to simulate L0 trigger routing across Skills…")));
            }else if hits.is_empty(){
                results=results.child(div().px(px(8.)).py(px(3.)).rounded(px(5.)).bg(visual::tint(0xe06c75,0.14)).text_size(px(11.5)).text_color(rgb(0xe06c75)).child(crate::i18n::text("No Skill matched this prompt")))
                    .child(div().id("router-fix-empty").h(px(26.)).px(px(9.)).rounded(px(999.)).bg(visual::tint(ACCENT,0.15)).border_1().border_color(visual::tint(ACCENT,0.38)).font_family(MONO_FONT).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(ACCENT)).flex().items_center().cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(ACCENT,0.28)).border_color(rgb(ACCENT)).text_color(rgb(TEXT))).child(crate::i18n::text("✦ Tune with Pi"))
                        .on_click({let prompt=crate::baseline::routing_pi_prompt(&q,&hits);cx.listener(move|this,_,w,cx|this.dispatch_to_pi(prompt.clone(),w,cx))}));
            }else{
                for (idx,hit) in hits.iter().take(3).enumerate(){
                    let color=if hit.score<=0{0xe06c75}else if idx==0&&!ambiguous{0x42b883}else if idx<=1&&ambiguous{0xe5a54b}else{0x4ea1ff};
                    let pos_preview:String=hit.pos_hits.iter().take(3).cloned().collect::<Vec<_>>().join("·");
                    let neg_preview:String=hit.neg_hits.iter().take(2).cloned().collect::<Vec<_>>().join("·");
                    let src=hit.source.clone();
                    let flow_ent=flow_entity.clone();
                    let title_tip:SharedString=format!("{}\n{}",hit.title,hit.source).into();
                    results=results.child(div().id(("router-hit",idx)).flex_none().h(px(28.)).max_w(px(320.)).px(px(9.)).rounded(px(6.)).bg(visual::tint(color,0.13)).border_1().border_color(visual::tint(color,0.34)).flex().items_center().gap(px(6.)).overflow_hidden().cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(color,0.22)).border_color(rgb(color)))
                        .tooltip(move|_,cx|cx.new(|_|Hint(title_tip.clone())).into())
                        .child(div().flex_none().font_family(MONO_FONT).text_size(px(10.5)).font_weight(FontWeight::BOLD).text_color(rgb(color)).child(format!("#{} {}pt",idx+1,hit.score)))
                        .child(div().min_w(px(0.)).max_w(px(150.)).truncate().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(hit.title.clone()))
                        .children((!pos_preview.is_empty()).then(||div().flex_none().px(px(4.5)).py(px(1.)).rounded(px(4.)).bg(visual::tint(0x42b883,0.16)).font_family(MONO_FONT).text_size(px(10.)).text_color(rgb(0x42b883)).child(format!("+{pos_preview}"))))
                        .children((!neg_preview.is_empty()).then(||div().flex_none().px(px(4.5)).py(px(1.)).rounded(px(4.)).bg(visual::tint(0xe06c75,0.16)).font_family(MONO_FONT).text_size(px(10.)).text_color(rgb(0xe06c75)).child(format!("−{neg_preview}"))))
                        .on_click(cx.listener(move|this,_,w,cx|{
                            let s=src.clone();
                            flow_ent.update(cx,|canvas,cx|canvas.select_root(s.clone(),cx));
                            this.select_file(s,false,w,cx);
                        })));
                }
                if ambiguous{
                    results=results.child(div().flex_none().px(px(6.)).py(px(2.)).rounded(px(4.)).bg(visual::tint(0xe5a54b,0.16)).font_family(MONO_FONT).text_size(px(10.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(0xe5a54b)).child(crate::i18n::text("⚠ Ambiguous top-2")));
                }
                let tune_prompt=crate::baseline::routing_pi_prompt(&q,&hits);
                results=results.child(div().id("router-tune-pi").flex_none().h(px(26.)).px(px(9.)).rounded(px(999.)).bg(visual::tint(ACCENT,0.15)).border_1().border_color(visual::tint(ACCENT,0.38)).font_family(MONO_FONT).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(ACCENT)).flex().items_center().cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(ACCENT,0.28)).border_color(rgb(ACCENT)).text_color(rgb(TEXT))).child(crate::i18n::text("✦ Tune with Pi"))
                    .on_click(cx.listener(move|this,_,w,cx|this.dispatch_to_pi(tune_prompt.clone(),w,cx))));
            }
            panel=panel.child(div().flex_none().h(px(40.)).px(px(12.)).bg(rgb(PANEL)).border_b_1().border_color(rgb(BORDER)).flex().items_center().gap(px(10.))
                .child(div().w(px(320.)).flex_none().child(input("router-sandbox-input",&self.router_query).h(px(30.))))
                .child(results));
        }
        if self.git.enabled{
            use crate::git_diff::Change;
            panel=panel.child(div().px(px(12.)).py(px(5.)).bg(rgb(PANEL)).border_b_1().border_color(rgb(BORDER)).flex().items_center().gap(px(10.)).flex_none().text_size(px(11.)).text_color(rgb(MUTED))
                .child(div().flex_1().min_w(px(0.)).truncate().child(self.git_status()))
                .children([Change::Added,Change::Modified,Change::Deleted].map(|change|div().flex_none().text_color(gpui::rgb(change.color())).child(change.label()))));
        }
        // Reserve the remaining column height explicitly for the entity.
        if self.flow_mode{panel.child(div().flex_1().min_h(px(0.)).w_full().overflow_hidden().child(flow_entity))}
        else{panel.child(div().flex_1().min_h(px(0.)).w_full().overflow_hidden().child(entity))}
    }
}

#[derive(Clone, Debug)]
struct ReferenceGroup { source:String, target:String, lines:Vec<usize>, missing:bool }
fn group_references(graph:&Graph,visible:&HashSet<String>)->Vec<ReferenceGroup>{
    let mut groups=std::collections::BTreeMap::<(String,String),ReferenceGroup>::new();
    for e in &graph.edges {
        if !visible.contains(&e.source)||!visible.contains(&e.target){continue;}
        let group=groups.entry((e.source.clone(),e.target.clone())).or_insert_with(||ReferenceGroup{source:e.source.clone(),target:e.target.clone(),lines:vec![],missing:e.missing});
        group.lines.push(e.line);
    }
    groups.into_values().map(|mut g|{g.lines.sort_unstable();g.lines.dedup();g}).collect()
}
// Camera state uses unrestricted screen pixels, never node coordinates.
fn pan_offset(start:Point<Pixels>,delta:Point<Pixels>)->Point<Pixels>{start+delta}
const MIN_ZOOM:f32=0.05;
const MAX_ZOOM:f32=3.;
fn drag_position(start:layout::Position,delta:Point<Pixels>,zoom:f32)->layout::Position{
    layout::Position{
        x:(start.x+f32::from(delta.x)/zoom).clamp(-layout::MAX_COORDINATE,layout::MAX_COORDINATE),
        y:(start.y+f32::from(delta.y)/zoom).clamp(-layout::MAX_COORDINATE,layout::MAX_COORDINATE),
    }
}
fn wheel_zoom(zoom:f32,delta:f32)->f32{
    if !delta.is_finite(){return zoom;}
    (zoom*(delta.clamp(-240.,240.)*0.0016).exp()).clamp(MIN_ZOOM,MAX_ZOOM)
}
fn zoom_offset(offset:Point<Pixels>,anchor:Point<Pixels>,old_zoom:f32,new_zoom:f32)->Point<Pixels>{
    // Keep the world-space point under the pointer at the same screen position.
    anchor-(anchor-offset)*(new_zoom/old_zoom)
}
fn marquee_hits(a:Point<Pixels>,b:Point<Pixels>,p:layout::Position,z:f32)->bool{
    a.x.min(b.x)<px((p.x+264.)*z)&&a.x.max(b.x)>px(p.x*z)
        &&a.y.min(b.y)<px((p.y+188.)*z)&&a.y.max(b.y)>px(p.y*z)
}
fn world_bounds(positions:&layout::Positions)->(f32,f32,f32,f32){
    positions.values().fold((f32::INFINITY,f32::INFINITY,f32::NEG_INFINITY,f32::NEG_INFINITY),|(x0,y0,x1,y1),p|(x0.min(p.x),y0.min(p.y),x1.max(p.x+264.),y1.max(p.y+188.)))
}
pub(crate) struct GraphCanvas {
    git:Option<std::sync::Arc<crate::git_diff::Snapshot>>,
    owner:WeakEntity<Studio>,
    revision:u64,
    graph:Option<Graph>,
    visible:HashSet<String>,
    saved_positions:layout::Positions,
    automatic_positions:layout::Positions,
    positions:layout::Positions,
    roles:layout::Roles,
    node_roles:HashMap<String,String>,
    meanings:HashMap<String,crate::meaning::Meaning>,
    incoming:HashMap<String,HashSet<String>>,
    outgoing:HashMap<String,HashSet<String>>,
    references:Vec<ReferenceGroup>,
    reference_menu:Option<ReferenceGroup>,
    selected:Option<String>,
    zoom:f32,
    group:Option<HashSet<String>>,
    marquee:Option<(Point<Pixels>,Point<Pixels>,HashSet<String>)>,
    drag:Option<(Point<Pixels>,layout::Positions)>,
    additive_click:bool,
    focus:FocusHandle,
    undo_moves:Vec<Vec<(String,Option<layout::Position>)>>,
    drag_moved:bool,
    camera:Point<Pixels>,
    viewport_bounds:Rc<Cell<Bounds<Pixels>>>,
    pan:Option<(Point<Pixels>,Point<Pixels>)>,
    minimap:minimap::MiniMapState,
}
impl GraphCanvas {
    fn new(owner:WeakEntity<Studio>,focus:FocusHandle)->Self{
        Self{git:None,owner,revision:u64::MAX,graph:None,visible:HashSet::new(),saved_positions:Default::default(),automatic_positions:Default::default(),positions:Default::default(),roles:Default::default(),node_roles:Default::default(),meanings:Default::default(),incoming:Default::default(),outgoing:Default::default(),references:vec![],reference_menu:None,selected:None,zoom:1.,group:None,marquee:None,drag:None,additive_click:false,focus,undo_moves:vec![],drag_moved:false,camera:Point::default(),viewport_bounds:Rc::new(Cell::new(Bounds::default())),pan:None,minimap:Default::default()}
    }
    fn sync(&mut self,revision:u64,graph:&Graph,visible:&HashSet<String>,saved:&layout::Positions,roles:&layout::Roles,selected:Option<&str>,zoom:f32,cx:&mut Context<Self>){
        let changed=self.revision!=revision || self.visible!=*visible;
        let roles_changed=self.roles!=*roles;
        let positions_changed=self.saved_positions!=*saved;
        let presentation_changed=self.selected.as_deref()!=selected || self.zoom!=zoom;
        if changed{
            if self.graph.as_ref().is_none_or(|old|old.root!=graph.root){self.undo_moves.clear();}
            if self.visible!=*visible||self.graph.as_ref().is_none_or(|old|old.root!=graph.root){self.camera=Point::default();self.pan=None;self.group=None;self.marquee=None;}
            self.graph=Some(graph.clone());self.revision=revision;self.visible=visible.clone();
            self.references=group_references(graph,visible);self.reference_menu=None;
            self.meanings=graph.flows.iter().map(|flow|(flow.source.clone(),flow.meaning.clone())).collect();
            self.automatic_positions=layout::automatic(graph,visible);
            self.incoming.clear();self.outgoing.clear();
            for e in &graph.edges {self.incoming.entry(e.target.clone()).or_default().insert(e.source.clone());self.outgoing.entry(e.source.clone()).or_default().insert(e.target.clone());}
        }
        if changed||roles_changed{self.roles=roles.clone();self.node_roles=role::index(graph,roles);}
        if changed||positions_changed {
            self.positions=self.automatic_positions.clone();
            for(id,p)in saved{if visible.contains(id){self.positions.insert(id.clone(),*p);}}
            self.saved_positions=saved.clone();self.drag=None;
        }
        self.selected=selected.map(str::to_string);self.zoom=zoom;
        if changed||roles_changed||positions_changed||presentation_changed{cx.notify();}
    }
    pub(crate) fn close_reference_menu(&mut self,cx:&mut Context<Self>){if self.reference_menu.take().is_some(){cx.notify();}}
    fn reference(&mut self,id:String,line:usize,window:&mut Window,cx:&mut Context<Self>){self.reference_menu=None;let _=self.owner.update(cx,|owner,cx|owner.reference(id,line,window,cx));cx.notify();}
    fn commit_drag(&mut self,cx:&mut Context<Self>){
        if let Some((_,start))=self.drag.take() && self.drag_moved{
            let moved=start.keys().filter_map(|id|self.positions.get(id).copied().map(|pos|(id.clone(),pos))).collect::<Vec<_>>();
            let previous=moved.iter().map(|(id,_)|(id.clone(),self.saved_positions.get(id).copied())).collect();
            if self.owner.update(cx,|owner,cx|{owner.positions.extend(moved);owner.save_layout(cx);}).is_ok(){
                if self.undo_moves.len()>=100{self.undo_moves.remove(0);}
                self.undo_moves.push(previous);
            }
        }
        if self.marquee.take().is_some(){cx.notify();}
    }
    fn undo_move(&mut self,cx:&mut Context<Self>){
        if self.drag.is_some()||self.marquee.is_some(){return;}
        if let Some(previous)=self.undo_moves.pop(){
            let _=self.owner.update(cx,|owner,cx|{
                for (id,position) in previous{
                    if let Some(position)=position{owner.positions.insert(id,position);}
                    else{owner.positions.remove(&id);}
                }
                owner.save_layout(cx);
            });
        }
    }
    fn end_pan(&mut self,cx:&mut Context<Self>){if self.pan.take().is_some(){cx.notify();}}
    fn set_zoom_at(&mut self,zoom:f32,anchor:Point<Pixels>,cx:&mut Context<Self>){
        let zoom=zoom.clamp(MIN_ZOOM,MAX_ZOOM);if (zoom-self.zoom).abs()<0.00001{return;}
        self.camera=zoom_offset(self.camera,anchor,self.zoom,zoom);
        self.zoom=zoom;
        let _=self.owner.update(cx,|owner,cx|{owner.zoom=zoom;cx.notify();});cx.notify();
    }
    fn fit_all(&mut self,cx:&mut Context<Self>){
        let bounds=self.viewport_bounds.get();
        if self.positions.is_empty()||bounds.size.width<=px(0.)||bounds.size.height<=px(0.){return;}
        let (min_x,min_y,max_x,max_y)=world_bounds(&self.positions);
        let zoom=((f32::from(bounds.size.width)-64.).max(1.)/(max_x-min_x)).min((f32::from(bounds.size.height)-64.).max(1.)/(max_y-min_y)).clamp(MIN_ZOOM,MAX_ZOOM);
        self.zoom=zoom;
        self.camera=point(bounds.size.width*0.5-px((min_x+max_x)*0.5*zoom),bounds.size.height*0.5-px((min_y+max_y)*0.5*zoom));
        self.pan=None;
        let _=self.owner.update(cx,|owner,cx|{owner.zoom=zoom;cx.notify();});cx.notify();
    }
    fn home(&mut self,cx:&mut Context<Self>){
        let target=self.graph.as_ref().and_then(|graph|graph.nodes.iter().find(|n|self.visible.contains(&n.id)&&self.node_roles.get(&n.id).is_some_and(|role|role=="main")).or_else(||graph.nodes.iter().find(|n|self.visible.contains(&n.id)&&n.kind=="skill"))).and_then(|n|self.positions.get(&n.id)).copied();
        if let Some(p)=target{
            let bounds=self.viewport_bounds.get();self.zoom=1.;self.camera=point(bounds.size.width*0.5-px(p.x+132.),bounds.size.height*0.5-px(p.y+82.));self.pan=None;
            let _=self.owner.update(cx,|owner,cx|{owner.zoom=1.;cx.notify();});cx.notify();
        }else{self.fit_all(cx);}
    }
    fn set_zoom(&mut self,zoom:f32,cx:&mut Context<Self>){
        let bounds=self.viewport_bounds.get();
        self.set_zoom_at(zoom,point(bounds.size.width*0.5,bounds.size.height*0.5),cx);
    }
}
impl Render for GraphCanvas {
    fn render(&mut self,_:&mut Window,cx:&mut Context<Self>)->impl IntoElement {
        let Some(graph)=&self.graph else{return div().size_full();};
        let positions=&self.positions;
        let visible=&self.visible;
        let z=self.zoom;
        let camera=self.camera;
        let viewport_bounds=self.viewport_bounds.clone();
        let canvas_id=cx.entity().entity_id();


        let links:Vec<_>=self.references.iter().filter_map(|e|Some((*positions.get(&e.source)?,*positions.get(&e.target)?,e.missing,visual::edge_style(self.selected.as_deref(),&e.source,&e.target)))).collect();

        let has_graph=!visible.is_empty();
        let mut layer=div().absolute().inset_0().overflow_hidden().child(canvas(move|bounds,_,app|{
            let previous=viewport_bounds.replace(bounds);
            if previous.size!=bounds.size{app.notify(canvas_id);}
        },move|bounds,_,w,_|{
            if has_graph {visual::graph_background(w,bounds,camera,z);}
            let b_min_x=bounds.origin.x-px(40.);
            let b_max_x=bounds.origin.x+bounds.size.width+px(40.);
            let b_min_y=bounds.origin.y-px(40.);
            let b_max_y=bounds.origin.y+bounds.size.height+px(40.);
            for (from,to,missing,mut style) in links {
                let start=bounds.origin+camera+point(px((from.x+264.)*z),px((from.y+94.)*z));
                let end=bounds.origin+camera+point(px(to.x*z),px((to.y+94.)*z));
                if start.x.max(end.x)<b_min_x||start.x.min(end.x)>b_max_x||start.y.max(end.y)<b_min_y||start.y.min(end.y)>b_max_y{continue;}
                if missing&&!style.related{style.color=0xdc8c95;}
                visual::connection(w,start,end,true,missing,style);
            }
        }).absolute().size_full());
        let vp_size=self.viewport_bounds.get().size;
        let vp_w=f32::from(vp_size.width);
        let vp_h=f32::from(vp_size.height);
        let cam_x=f32::from(camera.x);
        let cam_y=f32::from(camera.y);
        for (i,e) in self.references.iter().enumerate() {if let(Some(a),Some(b))=(positions.get(&e.source),positions.get(&e.target)) {
            let lx=cam_x+(a.x+264.+b.x)*0.5*z;
            let ly=cam_y+((a.y+b.y)*0.5+94.)*z-10.;
            if vp_w>0.&&vp_h>0.&&(lx< -120.||lx>vp_w+120.||ly< -60.||ly>vp_h+60.){continue;}
            let group=e.clone();
            let edge_style=visual::edge_style(self.selected.as_deref(),&e.source,&e.target);
            let label=if e.lines.len()==1{format!("L{}",e.lines[0])}else{format!("{} references",e.lines.len())};
            layer=layer.child(button(("reference",i),label,false,true).absolute().left(px(lx)).top(px(ly)).h(px(20.)).px(px(5.)).text_size(px(9.)).text_color(rgb(if edge_style.related{edge_style.color}else{DIM})).border_1().border_color(rgb(if edge_style.related{edge_style.color}else{BORDER}))
                .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
                .on_click(cx.listener(move|this,_,w,cx|{
                    if group.lines.len()==1 {this.reference(group.source.clone(),group.lines[0],w,cx);}
                    else {this.reference_menu=Some(group.clone());cx.notify();}
                })));
        }}
        for (i,n) in graph.nodes.iter().filter(|n|visible.contains(&n.id)).enumerate(){
            let p=positions[&n.id];
            if vp_w>0.&&vp_h>0.{
                let sx=cam_x+p.x*z;
                let sy=cam_y+p.y*z;
                if sx+264.*z< -80.||sx>vp_w+80.||sy+188.*z< -80.||sy>vp_h+80.{continue;}
            }
            let id=n.id.clone();let click_id=id.clone();let missing=n.kind=="missing";
            let tool=crate::core::is_tool(&n.kind);
            let origin=if matches!(n.kind.as_str(),"cli"|"mcp"){graph.edges.iter().find(|e|e.target==id).map(|e|(e.source.clone(),e.line))}else{None};
            let kind=self.node_roles.get(&n.id).map(String::as_str).unwrap_or("file");let color=if tool{0xd6a875}else{role::color(kind)};let selected=self.group.as_ref().map_or(self.selected.as_deref()==Some(&id),|g|g.contains(&id));
            let meaning=self.meanings.get(&n.id);
            let title=meaning.filter(|m|!m.action.text.is_empty()).map(|m|m.action.text.clone()).unwrap_or_else(||if n.title.is_empty(){n.label.clone()}else{n.title.clone()});
            let summary=meaning.and_then(|m|m.purpose.as_ref()).map(|p|p.text.clone()).unwrap_or_else(||n.summary.clone());
            let context=meaning.and_then(|m|m.condition.as_ref()).map(|p|format!("条件：{}",p.text)).unwrap_or_else(||n.headings.iter().take(3).cloned().collect::<Vec<_>>().join(" · "));
            let count_out=self.outgoing.get(n.id.as_str()).map_or(0,HashSet::len);let count_in=self.incoming.get(n.id.as_str()).map_or(0,HashSet::len);
            let doc_tokens=graph.flows.iter().find(|f|f.source==n.id).map(|f|f.total_tokens).unwrap_or(0);
            let hint=if kind=="subflow"&&!self.roles.contains_key(&n.id){" · inferred"}else{""};
            if let Some(change)=self.git.as_ref().and_then(|files|files.get(&id)).and_then(|file|file.change){
                layer=layer.child(super::git_changes::outline(camera.x+px(p.x*z),camera.y+px(p.y*z),px(264.*z),px(188.*z),change));
            }
            let mut node_card=div().id(("graph-node",i)).absolute().left(camera.x+px(p.x*z)).top(camera.y+px(p.y*z)).w(px(264.*z)).h(px(188.*z)).flex().flex_col().overflow_hidden().rounded(px(10.*z)).border_1().border_color(rgb(if selected{visual::INCOMING}else{BORDER})).bg(rgb(if selected{RAISED}else{0x21242a})).cursor(if self.pan.is_some(){CursorStyle::ClosedHand}else{CursorStyle::Arrow}).hover(|s|s.border_color(rgb(color)));
            if selected{node_card=node_card.shadow_md();}
            layer=layer.child(node_card
                .child(div().flex_1().min_h(px(0.)).px(px(13.*z)).py(px(10.*z)).flex().flex_col().gap(px(4.5*z))
                    .child(div().h(px(20.*z)).flex_none().flex().items_center().justify_between()
                        .child(div().flex().items_center().gap(px(5.*z)).text_size(px(10.*z)).line_height(px(14.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).child(div().w(px(6.*z)).h(px(6.*z)).rounded(px(3.*z)).bg(rgb(color))).child(format!("{}{}",if tool{match n.kind.as_str(){"cli"=>"CLI TOOL","mcp"=>"MCP TOOL","script"=>"SCRIPT",_=>"TOOL"}}else{role::label(kind)},hint)))
                        .children((doc_tokens>0).then(||div().px(px(6.*z)).py(px(1.5*z)).rounded(px(4.*z)).bg(visual::tint(color,0.12)).font_family(MONO_FONT).text_size(px(10.*z)).line_height(px(13.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(format!("{doc_tokens} tok")))))
                    .child(div().h(px(40.*z)).flex_none().flex().items_center().overflow_hidden().text_size(px(14.5*z)).line_height(px(19.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(title))
                    .child(div().h(px(5.5*z)).w_full().flex_none().rounded(px(999.)).bg(visual::tint(color,0.14)).overflow_hidden().child(div().h_full().w(px((238.*z*(if doc_tokens>0{(doc_tokens as f32/2000.).clamp(0.15,1.)}else{0.35})).max(8.*z))).rounded(px(999.)).bg(rgb(color))))
                    .child(div().font_family(MONO_FONT).text_size(px(10.*z)).line_height(px(13.*z)).text_color(rgb(DIM)).truncate().child(n.id.clone()))
                    .child(div().h(px(32.*z)).overflow_hidden().text_size(px(11.5*z)).line_height(px(16.*z)).text_color(rgb(MUTED)).child(summary))
                    .child(div().text_size(px(10.5*z)).line_height(px(14.*z)).text_color(rgb(DIM)).truncate().child(context)))
                .child(div().h(px(24.*z)).flex_none().px(px(13.*z)).border_t_1().border_color(visual::tint(BORDER,0.45)).flex().items_center().justify_between().font_family(MONO_FONT).text_size(px(10.*z)).line_height(px(14.*z)).text_color(rgb(DIM)).child(format!("↗ {count_out} out")).child(format!("↙ {count_in} in")))
                .on_mouse_down(MouseButton::Left,cx.listener(move|this,e:&MouseDownEvent,w,cx|{this.focus.focus(w,cx);let additive=e.modifiers.control||e.modifiers.platform;
                    this.additive_click=additive;this.drag_moved=false;this.drag=None;
                    let group=this.group.get_or_insert_with(||this.selected.iter().filter(|id|this.visible.contains(*id)).cloned().collect());
                    if additive && !group.insert(id.clone()){group.remove(&id);}
                    else{
                        if !group.contains(&id){group.clear();group.insert(id.clone());}
                        this.drag=Some((e.position,group.iter().filter_map(|id|this.positions.get(id).copied().map(|p|(id.clone(),p))).collect()));
                    }
                    cx.stop_propagation();cx.notify();}))
                .on_click(cx.listener(move|this,event:&ClickEvent,w,cx|{if !missing&&!this.drag_moved&&!this.additive_click{this.group=None;cx.notify();let pin=event.click_count()>1;let id=click_id.clone();let _=this.owner.update(cx,|owner,cx|if let Some((path,line))=&origin{owner.reference(path.clone(),*line,w,cx)}else{owner.select_file(id,pin,w,cx)});}})));
        }
        if let Some((a,b,_))=&self.marquee{
            let origin=self.viewport_bounds.get().origin;
            let (a,b)=(*a-origin,*b-origin);
            layer=layer.child(div().absolute().left(a.x.min(b.x)).top(a.y.min(b.y))
                .w(a.x.max(b.x)-a.x.min(b.x)).h(a.y.max(b.y)-a.y.min(b.y))
                .border_1().border_color(rgb(ACCENT)).bg(visual::tint(ACCENT,0.14)));
        }
        let minimap=self.minimap_view(cx);
        let viewport=div().id("graph-viewport").flex_1().min_h(px(0.)).relative().overflow_hidden()
            .child(div().id("graph-camera").size_full().overflow_hidden().track_focus(&self.focus).key_context("ReferenceGraph")
                .on_action(cx.listener(|this,_:&UndoGraphMove,_,cx|{cx.stop_propagation();this.undo_move(cx);}))
                // Explicit wheel handling: native scroll must not also shift the view.
                .on_scroll_wheel(cx.listener(|this,e:&ScrollWheelEvent,window,cx|{
                    window.prevent_default();cx.stop_propagation();
                    if this.drag.is_some()||this.pan.is_some()||this.marquee.is_some(){return;}
                    let delta=f32::from(e.delta.pixel_delta(px(20.)).y);
                    let anchor=e.position-this.viewport_bounds.get().origin;
                    this.set_zoom_at(wheel_zoom(this.zoom,delta),anchor,cx);
                }))
                .cursor(if self.pan.is_some(){CursorStyle::ClosedHand}else{CursorStyle::Arrow})
                .on_mouse_down(MouseButton::Left,cx.listener(|this,e:&MouseDownEvent,w,cx|{
                    this.focus.focus(w,cx);
                    let base=if e.modifiers.control||e.modifiers.platform{
                        this.group.clone().unwrap_or_else(||this.selected.iter().filter(|id|this.visible.contains(*id)).cloned().collect())
                    }else{HashSet::new()};
                    this.group=Some(base.clone());this.marquee=Some((e.position,e.position,base));cx.notify();
                }))
                .on_mouse_down(MouseButton::Right,cx.listener(|this,e:&MouseDownEvent,window,cx|{
                    this.drag=None;this.marquee=None;this.pan=Some((e.position,this.camera));
                    window.prevent_default();cx.stop_propagation();cx.notify();
                }))
                .on_mouse_up(MouseButton::Right,cx.listener(|this,_,_,cx|{this.end_pan(cx);cx.stop_propagation();}))
                .on_mouse_up_out(MouseButton::Right,cx.listener(|this,_,_,cx|this.end_pan(cx)))
                .on_mouse_move(cx.listener(|this,e:&MouseMoveEvent,_,cx|{
                    if e.pressed_button==Some(MouseButton::Right){
                        if let Some((start,offset))=this.pan{
                            this.camera=pan_offset(offset,e.position-start);
                            cx.stop_propagation();cx.notify();
                        }
                        return;
                    }
                    // Also recover if a release happened outside the application.
                    this.end_pan(cx);
                    if e.pressed_button!=Some(MouseButton::Left){return;}
                    if let Some((a,b,base))=&mut this.marquee{
                        *b=e.position;
                        let origin=this.viewport_bounds.get().origin+this.camera;
                        let mut group=base.clone();
                        group.extend(this.positions.iter().filter(|(_,p)|marquee_hits(*a-origin,*b-origin,**p,this.zoom)).map(|(id,_)|id.clone()));
                        this.group=Some(group);cx.notify();
                    }else if let Some((start,positions))=&this.drag{
                        let delta=e.position-*start;
                        if this.drag_moved||f32::from(delta.x).abs()+f32::from(delta.y).abs()>3.{
                            this.drag_moved=true;
                            for (id,pos) in positions{this.positions.insert(id.clone(),drag_position(*pos,delta,this.zoom));}
                            cx.notify();
                        }
                    }
                }))
                .on_mouse_up(MouseButton::Left,cx.listener(|this,_,_,cx|{this.commit_drag(cx);}))
                .on_mouse_up_out(MouseButton::Left,cx.listener(|this,_,_,cx|{this.commit_drag(cx);})).child(layer))
            .child(div().absolute().left(px(14.)).bottom(px(14.)).flex().gap(px(2.)).p(px(4.)).rounded(px(7.)).bg(rgb(PANEL)).border_1().border_color(rgb(BORDER)).occlude()
                .child(icon_button("zoom-minus",Icon::ZoomOut,"Zoom out",false,true).on_click(cx.listener(|this,_,_,cx|{this.set_zoom((this.zoom-0.1).max(MIN_ZOOM),cx);})))
                .child(icon_button("zoom-reset",Icon::ResetZoom,"Reset zoom to 100%",false,true).on_click(cx.listener(|this,_,_,cx|{this.set_zoom(1.,cx);})))
                .child(icon_button("zoom-plus",Icon::ZoomIn,"Zoom in",false,true).on_click(cx.listener(|this,_,_,cx|{this.set_zoom((this.zoom+0.1).min(MAX_ZOOM),cx);})))
                .child(caption(format!("{:.0}%",z*100.)))
                .child(icon_button("save-reference-layout",Icon::Save,"Save reference graph layout",false,true).on_click(cx.listener(|this,_,_,cx|{let _=this.owner.update(cx,|studio,cx|studio.save_layout(cx));})))
                .child(icon_button("fit-graph",Icon::Focus,"Fit all nodes",false,true).on_click(cx.listener(|this,_,_,cx|this.fit_all(cx))))
                .child(icon_button("home-skill",Icon::Skill,"Return to main Skill",false,true).on_click(cx.listener(|this,_,_,cx|this.home(cx)))))
            .child(minimap);

        // viewport uses flex_1, so its entity root MUST be a flex column.
        // A plain block root gives this child zero height and hides the whole graph.
        let mut root=div().size_full().min_h(px(0.)).relative().flex().flex_col().child(viewport)
            .child(div().flex_none().h(px(20.)).px(px(10.)).text_size(px(10.)).text_color(rgb(DIM)).child("Wheel: zoom · Right-drag: pan · Drag empty space: box select · Ctrl/Cmd-click: multi-select"));
        if let Some(group)=self.reference_menu.clone(){
            let mut menu=div().id("reference-menu").occlude().w(px(300.)).max_h(px(320.)).overflow_y_scroll().p(px(10.)).bg(rgb(POPOVER)).border_1().border_color(rgb(BORDER)).rounded(px(8.)).flex().flex_col().gap(px(5.))
                .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
                .child(caption(crate::i18n::text("Select reference location")));
            for line in group.lines {
                let source=group.source.clone();
                menu=menu.child(button(("reference-line",line),format!("Line {line}"),false,true).on_click(cx.listener(move|this,_,w,cx|this.reference(source.clone(),line,w,cx))));
            }
            root=root.child(div().absolute().inset_0().occlude().bg(rgba(0x00000060)).flex().justify_center().items_center().child(menu)
                .on_mouse_down(MouseButton::Left,cx.listener(|this,_,_,cx|{this.reference_menu=None;cx.notify();})));
        }
        root
    }
}
#[cfg(test)]mod tests{
 use super::*;
 #[::core::prelude::v1::test]fn wheel_zoom_direction_limits_and_anchor(){
  assert!(wheel_zoom(1.,60.)>1.);assert!(wheel_zoom(1.,-60.)<1.);
  assert_eq!(wheel_zoom(MAX_ZOOM,120.),MAX_ZOOM);assert_eq!(wheel_zoom(MIN_ZOOM,-120.),MIN_ZOOM);
  assert_eq!(wheel_zoom(1.,0.),1.);assert_eq!(wheel_zoom(1.,f32::NAN),1.);
  let offset=point(px(-100.),px(-200.));let anchor=point(px(250.),px(350.));
  let next=zoom_offset(offset,anchor,1.,1.5);
  assert_eq!((anchor-offset)/1.,(anchor-next)/1.5);
 }
 #[::core::prelude::v1::test]fn nodes_cross_origin_at_every_zoom_and_round_trip(){
  let start=layout::Position{x:40.,y:40.};
  for zoom in [0.05,0.5,1.,2.,3.]{
    let moved=drag_position(start,point(px(-100.*zoom),px(-120.*zoom)),zoom);
    assert_eq!(moved,layout::Position{x:-60.,y:-80.});
    let positions=layout::Positions::from([("node".into(),moved)]);
    let bytes=serde_json::to_vec(&layout::LayoutFile{version:1,positions:positions.clone(),roles:Default::default()}).unwrap();
    assert_eq!(layout::decode(&bytes).unwrap().positions,positions);
  }
 }
 #[::core::prelude::v1::test]fn marquee_hits_scaled_cards_in_either_drag_direction(){
  let p=layout::Position{x:100.,y:50.};
  let a=point(px(40.),px(20.));let b=point(px(60.),px(30.));
  assert!(marquee_hits(a,b,p,0.5));assert!(marquee_hits(b,a,p,0.5));
  assert!(!marquee_hits(a,b,p,1.));
 }
 #[::core::prelude::v1::test]fn pan_is_unbounded_and_reversible(){
  let start=point(px(-100.),px(-200.));
  assert_eq!(pan_offset(start,point(px(1000.),px(1000.))),point(px(900.),px(800.)));
  let moved=pan_offset(start,point(px(-1000000.),px(1000000.)));
  assert_eq!(pan_offset(moved,point(px(1000000.),px(-1000000.))),start);
 }
 #[::core::prelude::v1::test]fn duplicate_links_group_with_distinct_sorted_locations(){
  let graph=Graph{root:String::new(),entries:vec![],nodes:vec![],warnings:vec![],flows:vec![],edges:vec![
   crate::core::Edge{source:"a".into(),target:"b".into(),line:50,missing:false},
   crate::core::Edge{source:"a".into(),target:"b".into(),line:10,missing:false},
   crate::core::Edge{source:"a".into(),target:"b".into(),line:10,missing:false}]};
  let groups=group_references(&graph,&HashSet::from(["a".into(),"b".into()]));
  assert_eq!(groups.len(),1);assert_eq!(groups[0].lines,vec![10,50]);
 }
}
