//! Vertical section & context budget axis with document clicks and breadcrumb drill-down.
use super::*;
use crate::flow::{Flow,Call};
use super::visual;
use crate::ui::pi_trace::State;
const CARD_W:f32=340.;
fn semantic_height(m:&crate::meaning::Meaning)->f32{176.+if m.condition.is_some()||m.confirmation.is_some(){24.}else{0.}+if m.input.is_some(){18.}else{0.}+if m.output.is_some(){18.}else{0.}}
fn heat_color(tokens:usize,is_doc:bool)->u32{
 let (ok,mid,warn)=if is_doc{(600,1500,2500)}else{(220,550,1000)};
 if tokens==0{0x62c7c7}else if tokens<=ok{0x42b883}else if tokens<=mid{0x4ea1ff}else if tokens<=warn{0xe5a54b}else{0xe06c75}
}
fn fmt_tok(t:usize)->String{if t>=1000{format!("{:.1}k tok",t as f32/1000.)}else{format!("{t} tok")}}
fn fmt_num(t:usize)->String{if t>=1000{format!("{:.1}k",t as f32/1000.)}else{t.to_string()}}
fn fmt_delta(current:usize,head:usize)->Option<(String,u32)>{
 let diff=current as isize-head as isize;
 if diff==0{return None;}
 let abs=diff.unsigned_abs();
 let sign=if diff>0{"+"}else{"-"};
 let pct=if head>0{format!(" {:.0}%",(diff.abs() as f32/head as f32)*100.)}else{String::new()};
 let color=if diff<0{0x42b883}else{0xe5a54b};
 Some((format!("{sign}{}{pct}",fmt_num(abs)),color))
}
#[derive(Clone)]
struct Card{
 id:String,title:String,source:String,line:usize,x:f32,y:f32,h:f32,kind:&'static str,
 context_source:Option<String>,meaning:crate::meaning::Meaning,evidence:Option<(String,usize)>,
 tokens:usize,code_tokens:usize,sub_tokens:usize,share:f32,explicit:bool,
}
#[derive(Clone)]
struct Connection{from:usize,to:usize,side:bool}
#[derive(Default)]
struct Diagram{cards:Vec<Card>,edges:Vec<Connection>}
impl Diagram{
 // Only attribute a file to a stage when its call site is unambiguous.
 fn stage_trace(&self,trace:&HashMap<String,State>)->HashMap<usize,State>{
  let mut owners:HashMap<&str,Option<usize>>=HashMap::new();
  for edge in self.edges.iter().filter(|edge|edge.side){
   let mut root_stage=edge.from;
   while self.cards[root_stage].kind!="stage"{
    if let Some(p)=self.edges.iter().find(|e|e.side&&e.to==root_stage){root_stage=p.from;}else{break;}
   }
   owners.entry(&self.cards[edge.to].source)
    .and_modify(|owner|{if *owner!=Some(root_stage){*owner=None;}})
    .or_insert(Some(root_stage));
  }
  let rank=|s:State|match s{State::Running=>4,State::Failed=>3,State::Interrupted|State::Skipped=>2,State::Done=>1};
  let mut stages=HashMap::new();
  for (path,owner) in owners{
   if let (Some(index),Some(&state))=(owner,trace.get(path)){
    stages.entry(index).and_modify(|old|{if rank(state)>rank(*old){*old=state;}}).or_insert(state);
   }
  }
  stages
 }
 fn push(&mut self,card:Card)->usize{let index=self.cards.len();self.cards.push(card);index}
 fn call(&mut self,flows:&[Flow],call:&Call,id:String,x:f32,y:f32,source:&str,context:&crate::meaning::Meaning)->usize{
  let child=flows.iter().find(|f|f.source==call.target);
  let mut meaning=child.map(|f|f.meaning.clone()).unwrap_or_default();
  if let Some(condition)=&context.condition{meaning.condition=Some(condition.clone());}
  // Contextual condition belongs to the caller; target semantics keep their own source.
  let title=if meaning.action.text.is_empty(){call.title.clone()}else{meaning.action.text.clone()};
  let tokens=child.map_or(0,|f|f.total_tokens);
  let sub_tokens=child.map_or(0,|f|f.ref_tokens);
  self.push(Card{
   id,title,source:call.target.clone(),line:1,x,y,h:semantic_height(&meaning),
   kind:if call.tool{"tool"}else{"call"},context_source:context.condition.as_ref().map(|_|source.to_string()),
   meaning,evidence:Some((source.into(),call.line)),
   tokens,code_tokens:0,sub_tokens,share:0.,explicit:false,
  })
 }
 fn build(flows:&[Flow],root:&Flow)->Self{
  let mut diagram=Self::default();let x=600.;
  let mut previous=diagram.push(Card{
   id:root.source.clone(),
   title:if root.meaning.action.text.is_empty(){root.title.clone()}else{root.meaning.action.text.clone()},
   source:root.source.clone(),line:1,x,y:20.,h:semantic_height(&root.meaning),
   kind:if root.entry{"main"}else{"subroot"},context_source:None,meaning:root.meaning.clone(),evidence:None,
   tokens:root.total_tokens,code_tokens:root.frontmatter_tokens,sub_tokens:root.ref_tokens,share:1.,explicit:true,
  });
  let mut y=20.+diagram.cards[previous].h+64.;
  for stage in &root.stages{
   let id=format!("{}/stage/{}",root.source,stage.line);
   let index=diagram.push(Card{
    id:id.clone(),
    title:if stage.meaning.action.text.is_empty(){stage.title.clone()}else{stage.meaning.action.text.clone()},
    source:root.source.clone(),line:stage.line,x,y,h:semantic_height(&stage.meaning),
    kind:"stage",context_source:None,meaning:stage.meaning.clone(),evidence:None,
    tokens:stage.tokens,code_tokens:stage.code_tokens,sub_tokens:0,share:stage.share,explicit:stage.explicit,
   });
   diagram.edges.push(Connection{from:previous,to:index,side:false});previous=index;
   let cols_per_side=if stage.calls.len()>8{2usize}else{1usize};
   let mut slots=[y;4];
   let mut col_last:[Option<usize>;4]=[None;4];
   for(i,call)in stage.calls.iter().enumerate(){
    let side=i%2;
    let col=(i/2)%cols_per_side;
    let slot=side*2+col;
    let step=CARD_W+44.;
    let call_x=if side==0{x-76.-CARD_W-(col as f32)*step}else{x+CARD_W+76.+(col as f32)*step};
    let target=diagram.call(flows,call,format!("{id}/call/{}:{}",call.line,call.target),call_x,slots[slot],&root.source,&stage.meaning);
    let from_node=if col==0{index}else{col_last[side*2+col-1].unwrap_or(index)};
    diagram.edges.push(Connection{from:from_node,to:target,side:true});
    col_last[slot]=Some(target);
    slots[slot]+=diagram.cards[target].h+32.;
   }
   let max_slot=slots.into_iter().fold(y,f32::max);
   y=(y+diagram.cards[index].h+64.).max(max_slot+28.);
  }
  diagram
 }
}
#[derive(Clone,Debug,PartialEq)]
struct Location{source:String,camera:Point<Pixels>,zoom:f32,selected:Option<String>}
fn has_flow(flows:&[Flow],source:Option<&str>)->bool{source.is_some_and(|source|flows.iter().any(|f|f.source==source))}
fn restore(history:&mut Vec<Location>,index:usize)->Option<Location>{let location=history.get(index)?.clone();history.truncate(index);Some(location)}
pub(crate) struct FlowCanvas{
 git:Option<std::sync::Arc<crate::git_diff::Snapshot>>,
 baseline:Option<std::sync::Arc<crate::baseline::Baseline>>,
 profile:Option<std::sync::Arc<crate::baseline::TraceProfile>>,
 verdicts:HashMap<String,crate::baseline::EvalVerdict>,
 owner:WeakEntity<Studio>,graph:Option<Graph>,revision:u64,root:Option<String>,history:Vec<Location>,diagram:Diagram,selected:Option<String>,trace:HashMap<String,State>,stage_events:HashMap<(String,String),State>,metrics:HashMap<(String,String),String>,tool_failed:bool,
 camera:Point<Pixels>,zoom:f32,pan:Option<(Point<Pixels>,Point<Pixels>)>,bounds:Rc<Cell<Bounds<Pixels>>>,last_width:Pixels,center_pending:bool,
}
impl FlowCanvas{
 pub(super) fn new(owner:WeakEntity<Studio>)->Self{Self{git:None,baseline:None,profile:None,verdicts:HashMap::new(),owner,graph:None,revision:u64::MAX,root:None,history:vec![],diagram:Default::default(),selected:None,trace:HashMap::new(),stage_events:HashMap::new(),metrics:HashMap::new(),tool_failed:false,camera:Point::default(),zoom:0.78,pan:None,bounds:Rc::new(Cell::new(Bounds::default())),last_width:px(0.),center_pending:true}}
 pub(super) fn select_root(&mut self,source:String,cx:&mut Context<Self>){
  if self.root.as_deref()!=Some(source.as_str()){
   self.root=Some(source);self.selected=None;self.history.clear();self.center_pending=true;self.rebuild();cx.notify();
  }
 }
 pub(super) fn sync(&mut self,revision:u64,graph:&Graph,cx:&mut Context<Self>){
  if self.revision==revision{return;}let workspace_changed=self.graph.as_ref().is_none_or(|old|old.root!=graph.root);
  self.graph=Some(graph.clone());self.revision=revision;
  if workspace_changed{self.root=None;self.selected=None;self.history.clear();self.center_pending=true;}
  if !has_flow(&graph.flows,self.root.as_deref()){self.root=graph.flows.iter().find(|f|f.entry).map(|f|f.source.clone());self.history.clear();self.center_pending=true;}
  self.rebuild();cx.notify();
 }
 pub(super) fn set_trace(&mut self,trace:HashMap<String,State>,events:HashMap<(String,String),State>,metrics:HashMap<(String,String),String>,failed:bool,cx:&mut Context<Self>){if self.trace!=trace||self.stage_events!=events||self.metrics!=metrics||self.tool_failed!=failed{self.trace=trace;self.stage_events=events;self.metrics=metrics;self.tool_failed=failed;cx.notify();}}
 pub(super) fn set_git(&mut self,git:Option<std::sync::Arc<crate::git_diff::Snapshot>>,cx:&mut Context<Self>){if !super::super::git_changes::same_snapshot(&self.git,&git){self.git=git;cx.notify();}}
 pub(super) fn set_baseline(&mut self,baseline:Option<std::sync::Arc<crate::baseline::Baseline>>,cx:&mut Context<Self>){
  let same=match(&self.baseline,&baseline){(Some(a),Some(b))=>std::sync::Arc::ptr_eq(a,b),(None,None)=>true,_=>false};
  if !same{self.baseline=baseline;cx.notify();}
 }
 pub(super) fn set_profile(&mut self,profile:std::sync::Arc<crate::baseline::TraceProfile>,verdicts:HashMap<String,crate::baseline::EvalVerdict>,cx:&mut Context<Self>){
  let same_prof=self.profile.as_ref().is_some_and(|a|std::sync::Arc::ptr_eq(a,&profile));
  if !same_prof||self.verdicts!=verdicts{
   self.profile=Some(profile);
   self.verdicts=verdicts;
   cx.notify();
  }
 }
 fn trace_state(&self,card:&Card)->Option<crate::ui::pi_trace::State>{
  if card.kind=="stage" {return None;}
  if matches!(card.kind,"call"|"tool")&&self.diagram.cards.iter().filter(|c|matches!(c.kind,"call"|"tool")&&c.source==card.source).count()!=1{return None;}
  self.trace.get(&card.source).copied()
 }
 fn rebuild(&mut self){self.diagram=self.graph.as_ref().and_then(|g|g.flows.iter().find(|f|Some(&f.source)==self.root.as_ref()).map(|root|Diagram::build(&g.flows,root))).unwrap_or_default();if self.selected.as_ref().is_some_and(|id|!self.diagram.cards.iter().any(|n|&n.id==id)){self.selected=None;}}
 fn source(&self,path:String,line:usize,window:&mut Window,cx:&mut Context<Self>)->bool{
  self.owner.update(cx,|owner,cx|{
   if !owner.composition_ready(window,cx){return false;}
   owner.reference(path.clone(),line,window,cx);
   true // Accepted; disk loading and source-line navigation complete asynchronously.
  }).unwrap_or(false)
 }
 fn dispatch_pi(&self,prompt:String,window:&mut Window,cx:&mut Context<Self>){
  let _=self.owner.update(cx,|owner,cx|owner.dispatch_to_pi(prompt,window,cx));
 }
 fn enter(&mut self,target:&str,cx:&mut Context<Self>){
  if self.root.as_deref()==Some(target)||!self.graph.as_ref().is_some_and(|g|has_flow(&g.flows,Some(target))){return;}
  if let Some(source)=self.root.clone(){self.history.push(Location{source,camera:self.camera,zoom:self.zoom,selected:self.selected.clone()});}
  self.root=Some(target.into());self.selected=Some(target.into());self.zoom=0.78;self.center_pending=true;self.pan=None;self.rebuild();cx.notify();
 }
 fn go_back(&mut self,index:usize,cx:&mut Context<Self>){
  let Some(location)=restore(&mut self.history,index)else{return;};
  if !self.graph.as_ref().is_some_and(|g|has_flow(&g.flows,Some(&location.source))){self.go_back(index.saturating_sub(1),cx);return;}
  self.root=Some(location.source);self.selected=location.selected;self.camera=location.camera;self.zoom=location.zoom;self.center_pending=false;self.pan=None;self.rebuild();cx.notify();
 }
 fn zoom_at(&mut self,zoom:f32,anchor:Point<Pixels>,cx:&mut Context<Self>){let zoom=zoom.clamp(MIN_ZOOM,MAX_ZOOM);self.camera=zoom_offset(self.camera,anchor,self.zoom,zoom);self.zoom=zoom;cx.notify();}
 fn fit(&mut self,cx:&mut Context<Self>){
  if self.diagram.cards.is_empty(){return;}let bounds=self.bounds.get().size;
  let (x0,y0,x1,y1)=self.diagram.cards.iter().fold((f32::INFINITY,f32::INFINITY,f32::NEG_INFINITY,f32::NEG_INFINITY),|(x0,y0,x1,y1),n|(x0.min(n.x),y0.min(n.y),x1.max(n.x+CARD_W),y1.max(n.y+n.h)));
  let fit_w=((f32::from(bounds.width)-64.).max(1.)/(x1-x0)).clamp(MIN_ZOOM,MAX_ZOOM);
  let fit_all=((f32::from(bounds.height)-64.).max(1.)/(y1-y0)).min(fit_w).clamp(MIN_ZOOM,MAX_ZOOM);
  if fit_all<0.38&&fit_w>=0.38{
   self.zoom=fit_w.min(0.85);
   self.camera=point(bounds.width*0.5-px((x0+x1)*0.5*self.zoom),px(22.));
  }else{
   self.zoom=fit_all;
   self.camera=point(bounds.width*0.5-px((x0+x1)*0.5*self.zoom),bounds.height*0.5-px((y0+y1)*0.5*self.zoom));
  }
  self.last_width=bounds.width;
  cx.notify();
 }
}
impl Render for FlowCanvas{
 fn render(&mut self,window:&mut Window,cx:&mut Context<Self>)->impl IntoElement{
  let extent=self.bounds.get().size;
  if extent.width>px(0.){
   if self.center_pending||self.last_width!=extent.width{
    let (x0,x1)=self.diagram.cards.iter().fold((600.0f32,600.+CARD_W),|(x0,x1),n|(x0.min(n.x),x1.max(n.x+CARD_W)));
    let fit_w=((f32::from(extent.width)-56.).max(1.)/(x1-x0).max(1.)).clamp(0.58,0.85);
    self.zoom=fit_w;
    self.camera=point(extent.width*0.5-px((600.+CARD_W*0.5)*self.zoom),if self.center_pending{px(22.)}else{self.camera.y});
    self.center_pending=false;
    self.last_width=extent.width;
   }
  }
  let z=self.zoom;let camera=self.camera;let bounds_cell=self.bounds.clone();let entity_id=cx.entity().entity_id();
  let current_flow=self.graph.as_ref().and_then(|g|g.flows.iter().find(|f|Some(&f.source)==self.root.as_ref())).cloned();
  let mut stage_trace=self.diagram.stage_trace(&self.trace);
  if let Some(flow)=&current_flow{
   for (i,card) in self.diagram.cards.iter().enumerate().filter(|(_,c)|c.kind=="stage"){
    if let Some(stage)=flow.stages.iter().find(|s|s.line==card.line){
     if flow.stages.iter().filter(|s|s.title==stage.title).count()==1{
      if let Some(&state)=self.stage_events.get(&(flow.source.clone(),stage.title.clone())){stage_trace.insert(i,state);}
     }
    }
   }
  }
  let states:Vec<_>=self.diagram.cards.iter().enumerate().map(|(i,card)|stage_trace.get(&i).copied().or_else(||self.trace_state(card))).collect();
  let running=State::Running;
  let pulse=if states.contains(&Some(running)){
   window.request_animation_frame();
   use std::sync::OnceLock;
   static START:OnceLock<std::time::Instant>=OnceLock::new();
   (START.get_or_init(std::time::Instant::now).elapsed().as_secs_f32()*5.).sin()*0.5+0.5
  }else{0.};
  let runtime_color=|state:crate::ui::pi_trace::State|if state==running{0x4e80dd+(((pulse*71.)as u32)<<8)+(pulse*34.)as u32}else{state.color()};
  let segments:Vec<_>=self.diagram.edges.iter().map(|edge|{let a=&self.diagram.cards[edge.from];let b=&self.diagram.cards[edge.to];(a.x,a.y,a.h,b.x,b.y,b.h,edge.side,(if edge.side {self.trace_state(b)}else{None}).map(|state|visual::EdgeStyle{color:runtime_color(state),width:if state==running{2.5+pulse*2.}else{3.},alpha:1.,related:true}).unwrap_or_else(||visual::edge_style(self.selected.as_deref(),&a.id,&b.id)))}).collect();
  let has_graph=!self.diagram.cards.is_empty();
  let last_w=self.last_width;
  let mut content=div().absolute().inset_0().overflow_hidden().child(canvas(move|bounds,_,app|{let old=bounds_cell.replace(bounds);if old.size!=bounds.size||bounds.size.width!=last_w{app.notify(entity_id);}},move|bounds,_,window,_|{
   if has_graph {visual::graph_background(window,bounds,camera,z);}
   let b_min_x=bounds.origin.x-px(40.);
   let b_max_x=bounds.origin.x+bounds.size.width+px(40.);
   let b_min_y=bounds.origin.y-px(40.);
   let b_max_y=bounds.origin.y+bounds.size.height+px(40.);
   for(ax,ay,ah,bx,by,bh,side,style)in segments{
    let (from,to)=if side{if bx<ax{((ax,ay+ah*0.5),(bx+CARD_W,by+bh*0.5))}else{((ax+CARD_W,ay+ah*0.5),(bx,by+bh*0.5))}}else{((ax+CARD_W*0.5,ay+ah),(bx+CARD_W*0.5,by))};
    let start=bounds.origin+camera+point(px(from.0*z),px(from.1*z));let end=bounds.origin+camera+point(px(to.0*z),px(to.1*z));
    if start.x.max(end.x)<b_min_x||start.x.min(end.x)>b_max_x||start.y.max(end.y)<b_min_y||start.y.min(end.y)>b_max_y{continue;}
    if !side&&!style.related{
     let spine=bounds.origin+camera+point(px(from.0*z-2.*z),px(from.1*z));
     let h=end.y-start.y;
     if h>px(2.){
      window.paint_quad(fill(Bounds::new(spine,size(px((4.*z).max(2.5)),h)),visual::tint(0x4ea1ff,0.22)).corner_radii(px(2.)));
     }
    }
    visual::connection(window,start,end,side,side,style);
   }
  }).absolute().size_full());
  let compact=z<0.42;
  let view_w=f32::from(extent.width);
  let view_h=f32::from(extent.height);
  let cam_x=f32::from(camera.x);
  let cam_y=f32::from(camera.y);
  for(i,card)in self.diagram.cards.iter().enumerate(){
   if view_w>0.&&view_h>0.{
    let sx=cam_x+card.x*z;
    let sy=cam_y+card.y*z;
    let sw=CARD_W*z;
    let sh=card.h*z;
    if sx+sw< -80.||sx>view_w+80.||sy+sh< -80.||sy>view_h+80.{continue;}
   }
   let is_doc=matches!(card.kind,"main"|"subroot"|"call");
   let color=match card.kind{
    "main"=>0xb5a2ce,
    "tool"=>0xd6a875,
    "subroot"|"call"=>if card.tokens>0{heat_color(card.tokens,true)}else{0x62c7c7},
    _=>heat_color(card.tokens,false),
   };
   let (label,_glyph)=match card.kind{
    "main"=>("SKILL ENTRY",Icon::Skill),
    "subroot"=>("SUBFLOW",Icon::Skill),
    "call"=>("REFERENCE",Icon::Branch),
    "tool"=>(if card.source.starts_with("cli:"){"CLI TOOL"}else if card.source.starts_with("mcp:"){"MCP TOOL"}else{"TOOL"},Icon::Terminal),
    _=>if card.explicit{("STEP",Icon::Layers)}else{("SECTION",Icon::Layers)},
   };
   let runtime=states[i];let selected=self.selected.as_deref()==Some(card.id.as_str());
   let missed_ref=self.tool_failed&&card.kind=="call"&&runtime.is_none();
   let heavy=(!is_doc&&card.tokens>600)||(is_doc&&card.tokens>2000);
   let heat_border=if card.tokens>0{visual::tint(color,if heavy{0.68}else{0.26})}else{rgb(BORDER)};
   let border_rgba=if missed_ref{rgb(0xe5a54b)}else{runtime.map(|s|rgb(runtime_color(s))).unwrap_or(if selected{rgb(visual::INCOMING)}else{heat_border})};
   let (path,line)=if card.kind=="tool"&&(card.source.starts_with("cli:")||card.source.starts_with("mcp:")){card.evidence.clone().unwrap_or((card.source.clone(),card.line))}else{(card.source.clone(),card.line.max(1))};let click_path=path.clone();let click_line=line;let is_call=card.kind=="call";
   let select_id=card.id.clone();let source_id=card.id.clone();
   let filename=card.source.rsplit('/').next().unwrap_or(&card.source).to_string();
   let mut actions=div().flex_none().flex().items_center().gap(px(5.*z)).font_family(MONO_FONT);
   if card.kind=="call"{
    if let Some((hits,runs,pct))=self.profile.as_ref().and_then(|p|p.hit_rate(&card.source)){
     let (prof_label,prof_color,prof_action)=if runs>=2&&pct>=80&&card.tokens>0&&card.tokens<=650{
      (format!("🔥 {hits}/{runs} · ✦ Inline"),0x42b883u32,Some(true))
     }else if runs>=3&&hits==0{
      (format!("❄ 0/{runs} · ✦ Prune"),0x4ea1ffu32,Some(false))
     }else{
      (format!("Hit {hits}/{runs} ({pct}%)"),0x62c7c7u32,None)
     };
     let ref_src=card.source.clone();let ref_ev=card.evidence.clone().unwrap_or((card.source.clone(),card.line.max(1)));
     let pill=div().id(("flow-prof-hit",i)).px(px(6.*z)).py(px(1.5*z)).rounded(px(999.)).bg(visual::tint(prof_color,0.15)).border_1().border_color(visual::tint(prof_color,0.38)).text_size(px(9.5*z)).line_height(px(13.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(prof_color)).child(prof_label);
     actions=actions.child(if let Some(inline_it)=prof_action{
      pill.cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(prof_color,0.28)).border_color(rgb(prof_color)).text_color(rgb(TEXT)))
       .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
       .on_click(cx.listener(move|this,_,w,cx|{
        cx.stop_propagation();
        let prompt=if inline_it{
         format!("Multi-run Pi Trace profiling shows reference `{ref_src}` (linked at `{}:{}`) was read in {hits}/{runs} runs ({pct}%). Because it is small and needed on almost every turn, inline its essential content directly into `{}` around line {} to eliminate an extra `read` tool round-trip.",ref_ev.0,ref_ev.1,ref_ev.0,ref_ev.1)
        }else{
         format!("Multi-run Pi Trace profiling shows reference `{ref_src}` (linked at `{}:{}`) had 0/{runs} reads across recent runs. Inspect `{ref_src}` and `{}:{}`: either sharpen the routing condition so the agent knows when to read it, or archive/remove it if obsolete.",ref_ev.0,ref_ev.1,ref_ev.0,ref_ev.1)
        };
        this.dispatch_pi(prompt,w,cx);
       }))
     }else{pill});
    }
   }else if card.kind=="tool"&&card.source.starts_with("cli:"){
    let bin=card.source.trim_start_matches("cli:").to_string();
    let ok=crate::diagnostics::executable_in_path(&bin);
    let (cli_lbl,cli_col)=if ok{("✓ PATH",0x42b883u32)}else{("⚠ Missing PATH",0xe06c75u32)};
    actions=actions.child(div().px(px(5.5*z)).py(px(1.5*z)).rounded(px(999.)).bg(visual::tint(cli_col,0.15)).border_1().border_color(visual::tint(cli_col,0.36)).text_size(px(9.5*z)).line_height(px(13.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(cli_col)).child(cli_lbl));
   }
   if missed_ref{
    let miss_src=card.source.clone();let miss_ev=card.evidence.clone().unwrap_or((card.source.clone(),card.line.max(1)));
    actions=actions.child(div().id(("flow-missed-ref",i)).px(px(6.5*z)).py(px(1.5*z)).rounded(px(999.)).bg(visual::tint(0xe5a54b,0.18)).border_1().border_color(visual::tint(0xe5a54b,0.45)).text_size(px(9.5*z)).line_height(px(13.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(0xe5a54b)).cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(0xe5a54b,0.3)).border_color(rgb(0xe5a54b)).text_color(rgb(TEXT))).child(crate::i18n::text("⚠ Missed · Fix"))
     .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
     .on_click(cx.listener(move|this,_,w,cx|{
      cx.stop_propagation();
      let prompt=format!("During the last Pi run, a tool call failed while reference `{miss_src}` (linked at `{}:{}`) was never read. Strengthen the routing condition at `{}:{}` so the agent explicitly reads `{miss_src}` before executing the corresponding command/tool.",miss_ev.0,miss_ev.1,miss_ev.0,miss_ev.1);
      this.dispatch_pi(prompt,w,cx);
     })));
   }
   if (card.kind=="stage"&&card.tokens>=350&&card.line>0)||(card.kind=="main"&&card.tokens>2000){
    let slim_src=card.source.clone();let slim_title=card.title.clone();let slim_line=card.line.max(1);let slim_tok=card.tokens;let slim_share=(card.share*100.).round() as usize;let is_main=card.kind=="main";
    let slim_label=if is_main{crate::i18n::text("✦ Slim Skill")}else{crate::i18n::text("✦ Slim")};
    actions=actions.child(div().id(("flow-slim-pi",i)).px(px(6.5*z)).py(px(1.5*z)).rounded(px(999.)).bg(visual::tint(color,0.16)).border_1().border_color(visual::tint(color,0.42)).text_size(px(9.5*z)).line_height(px(13.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(color)).cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(color,0.28)).border_color(rgb(color)).text_color(rgb(TEXT))).child(slim_label)
     .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
     .on_click(cx.listener(move|this,_,w,cx|{
      cx.stop_propagation();
      let prompt=if is_main{
       format!("Slim entry Skill `{slim_src}` (~{slim_tok} tokens): identify the heaviest inline sections, extract detailed reference tables/examples/edge-cases into `references/*.md`, and keep `{slim_src}` concise with clear progressive-disclosure links.")
      }else{
       format!("Refactor heavy section `## {slim_title}` in `{slim_src}` (around line {slim_line}, ~{slim_tok} tokens / {slim_share}% of document): extract detailed tables, examples, or long blocks into a dedicated `references/*.md` file and replace them in `{slim_src}` with a concise routing summary and Markdown link.")
      };
      this.dispatch_pi(prompt,w,cx);
     })));
   }
   if card.code_tokens>0&&card.kind=="stage"{
    actions=actions.child(div().px(px(5.5*z)).py(px(1.5*z)).rounded(px(4.*z)).bg(visual::tint(0xd6a875,0.13)).text_size(px(9.5*z)).line_height(px(13.*z)).text_color(rgb(0xd6a875)).child(format!("code {}",fmt_num(card.code_tokens))));
   }
   if let Some((source,ev_line))=&card.evidence{let source=source.clone();let ev_line=*ev_line;let evidence_id=card.id.clone();
    let src_name=source.rsplit('/').next().unwrap_or(&source);
    let cite_label=if src_name==filename{format!("↗ 引用 L{ev_line}")}else{format!("↗ {src_name}:{ev_line}")};
    actions=actions.child(div().id(("flow-evidence",i)).px(px(6.5*z)).py(px(1.5*z)).rounded(px(4.*z)).bg(visual::tint(color,0.12)).border_1().border_color(visual::tint(color,0.28)).text_size(px(9.5*z)).line_height(px(13.*z)).text_color(rgb(color)).cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(color,0.22)).border_color(rgb(color)).text_color(rgb(TEXT))).child(cite_label)
     .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation()).on_click(cx.listener(move|this,_,w,cx|{cx.stop_propagation();this.selected=Some(evidence_id.clone());cx.notify();this.source(source.clone(),ev_line,w,cx);})));
   }else{
    actions=actions.child(div().px(px(5.5*z)).py(px(1.*z)).rounded(px(3.5*z)).bg(visual::tint(color,0.08)).text_size(px(9.5*z)).line_height(px(13.*z)).text_color(rgb(MUTED)).child(format!("L{line}")));
   }
   let footer=div().h(px(24.*z)).flex_none().flex().items_center().justify_between().gap(px(6.*z)).border_t_1().border_color(visual::tint(BORDER,0.45)).pt(px(3.*z))
    .child(div().id(("flow-source",i)).flex_1().min_w(px(0.)).flex().items_center().gap(px(5.*z)).font_family(MONO_FONT).text_size(px(10.*z)).line_height(px(14.*z)).text_color(rgb(MUTED)).cursor(CursorStyle::PointingHand).hover(|s|s.text_color(rgb(TEXT)))
     .child(icon(Icon::File).size(px(11.*z)).text_color(rgb(color)))
     .child(div().truncate().child(filename.clone()))
     .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation()).on_click(cx.listener(move|this,_,w,cx|{cx.stop_propagation();this.selected=Some(source_id.clone());cx.notify();this.source(path.clone(),line,w,cx);})))
    .child(actions);
   let mut background=rgb(if selected{RAISED}else{0x21242a});
   if let Some(state)=runtime{
    let tint=gpui::rgb(runtime_color(state));
    let strength=if state==running{0.18+pulse*0.14}else{0.18};
    background.r+=(tint.r-background.r)*strength;
    background.g+=(tint.g-background.g)*strength;
    background.b+=(tint.b-background.b)*strength;
   }else{
    let tint=gpui::rgb(color);
    let strength=if heavy{0.065}else{0.025};
    background.r+=(tint.r-background.r)*strength;
    background.g+=(tint.g-background.g)*strength;
    background.b+=(tint.b-background.b)*strength;
   }
   let (hero_val,hero_unit,sub_metric)=match card.kind{
    "main"|"subroot"=>{
     let base_tot=self.baseline.as_ref().and_then(|b|b.flows.get(&card.source)).map(|f|f.total_tokens);
     let head_tot=self.git.as_ref().and_then(|files|files.get(&card.source)).and_then(|f|f.head_total_tokens);
     let delta_str=base_tot.and_then(|h|fmt_delta(card.tokens,h)).or_else(||head_tot.and_then(|h|fmt_delta(card.tokens,h))).map(|(d,_)|d);
     let sub=if let Some(d)=delta_str{format!("Δ{d}")}else if card.sub_tokens>0{format!("+{} lazy",fmt_num(card.sub_tokens))}else{"entry".into()};
     (fmt_num(card.tokens),"tok",sub)
    },
    "call"=>(if card.tokens>0{format!("+{}",fmt_num(card.tokens))}else{format!("L{}",card.line)},if card.tokens>0{"tok"}else{""},if card.sub_tokens>0{format!("∑{}",fmt_num(card.tokens+card.sub_tokens))}else{String::new()}),
    "stage"=>{
     let base_stg=self.baseline.as_ref().and_then(|b|b.flows.get(&card.source)).and_then(|f|f.stages.get(&card.title)).copied();
     let stg_delta=base_stg.and_then(|h|fmt_delta(card.tokens,h)).map(|(d,_)|d);
     let sub=if let Some(d)=stg_delta{format!("Δ{d}")}else if card.tokens>0{format!("{:.0}%",card.share*100.)}else{String::new()};
     (if card.tokens>0{fmt_num(card.tokens)}else{format!("L{}",card.line)},if card.tokens>0{"tok"}else{""},sub)
    },
    _=>(format!("L{}",card.line),"",String::new()),
   };
   let bar_ratio=match card.kind{
    "stage"=>card.share.clamp(0.05,1.),
    "main"|"subroot"|"call"=>(card.tokens as f32/2000.).clamp(0.08,1.),
    _=>0.,
   };
   let code_ratio=if card.kind=="stage"&&card.tokens>0{(card.code_tokens as f32/card.tokens as f32).clamp(0.,1.)}else{0.};
   let mut card_view=div().id(SharedString::from(format!("flow-card:{}",card.id))).absolute().left(camera.x+px(card.x*z)).top(camera.y+px(card.y*z))
    .w(px(CARD_W*z)).h(px(card.h*z)).bg(background).rounded(px(11.*z)).border_color(border_rgba).overflow_hidden().flex().flex_col().cursor(CursorStyle::Arrow);
   if selected||runtime.is_some(){card_view=card_view.shadow_md();}
   card_view=if selected||runtime.is_some(){card_view.border_2()}else{card_view.border_1()};
   let track_w=(CARD_W-28.)*z;
   let fill_w=(track_w*bar_ratio).max(if bar_ratio>0.{6.*z}else{0.});
   let code_w=fill_w*code_ratio;
   card_view=card_view
    .child(div().flex_1().min_h(px(0.)).px(px(14.*z)).py(px(11.*z)).flex().flex_col().gap(px(5.5*z))
     .child(div().h(px(21.*z)).flex_none().flex().items_center().justify_between()
      .child(div().flex().items_center().gap(px(5.5*z)).text_color(rgb(color)).text_size(px(10.5*z)).line_height(px(14.*z)).font_weight(FontWeight::SEMIBOLD)
       .child(div().w(px(6.5*z)).h(px(6.5*z)).rounded(px(3.5*z)).bg(rgb(runtime.map(runtime_color).unwrap_or(color))))
       .child(if runtime==Some(crate::ui::pi_trace::State::Running){crate::i18n::text("● RUNNING")}else if runtime==Some(State::Skipped){crate::i18n::text("SKIPPED")}else{crate::i18n::text(label)}))
      .child(div().flex().items_baseline().gap(px(3.5*z)).px(px(7.5*z)).py(px(2.*z)).rounded(px(5.*z)).bg(visual::tint(color,if heavy{0.18}else{0.11})).font_family(MONO_FONT)
       .child(div().text_size(px(12.*z)).line_height(px(15.*z)).font_weight(FontWeight::BOLD).text_color(rgb(if selected{visual::INCOMING}else{TEXT})).child(hero_val))
       .children((!hero_unit.is_empty()).then(||div().text_size(px(9.5*z)).line_height(px(13.*z)).text_color(rgb(color)).child(hero_unit)))
       .children((!sub_metric.is_empty()).then(||div().ml(px(3.*z)).text_size(px(9.5*z)).line_height(px(13.*z)).text_color(rgb(MUTED)).child(format!("· {sub_metric}"))))))
     .child(div().h(px(if compact{44.*z}else{40.*z})).flex_none().flex().items_center().overflow_hidden().text_size(px(14.5*z)).line_height(px(19.*z)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(div().w_full().min_w(px(0.)).line_clamp(2).child(card.title.clone())))
     .children((!compact&&bar_ratio>0.).then(||div().h(px(6.*z)).w(px(track_w)).flex_none().rounded(px(999.)).bg(visual::tint(color,0.14)).relative().overflow_hidden()
      .child(div().h_full().w(px(fill_w.max(6.*z))).rounded(px(999.)).bg(rgb(runtime.map(runtime_color).unwrap_or(color))))
      .children((code_w>2.*z).then(||div().absolute().top_0().left(px((fill_w-code_w).max(0.))).h_full().w(px(code_w.max(4.*z))).rounded(px(999.)).bg(rgb(0xd6a875))))))
     .children((!compact).then(||{
      let purpose=card.meaning.purpose.as_ref();let purpose_path=card.source.clone();let purpose_id=card.id.clone();
      let purpose_line=purpose.map_or(card.line,|p|p.line);
      let summary_text=purpose.map(|p|p.text.clone()).unwrap_or_else(||if is_doc{format!("双击进入子视图 · 单击打开 {}",filename)}else{format!("第 {} 行章节内容",card.line)});
      div().id(("card-purpose",i)).flex_1().min_h(px(0.)).overflow_hidden().text_size(px(11.5*z)).line_height(px(16.*z)).text_color(rgb(MUTED))
       .child(summary_text)
       .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
       .on_click(cx.listener(move|this,event:&ClickEvent,w,cx|{cx.stop_propagation();this.selected=Some(purpose_id.clone());let opened=this.source(purpose_path.clone(),purpose_line,w,cx);if opened&&is_call&&event.click_count()>1{this.enter(&purpose_path,cx);}cx.notify();}))
     }))
     .children((!compact&&(card.meaning.condition.is_some()||card.meaning.confirmation.is_some())).then(||{
      let mut tags=div().h(px(20.*z)).flex_none().flex().items_center().gap(px(5.*z)).overflow_hidden().font_family(MONO_FONT);
      if let Some(condition)=&card.meaning.condition{
       let path=card.context_source.clone().unwrap_or_else(||card.source.clone());let line=condition.line;let id=card.id.clone();
       let label:String=condition.text.chars().take(16).collect();
       tags=tags.child(div().id(("card-condition",i)).max_w(px(205.*z)).h(px(18.*z)).px(px(6.*z)).rounded(px(4.*z)).bg(visual::tint(0x62c7c7,0.12)).border_1().border_color(visual::tint(0x62c7c7,0.3)).text_size(px(9.*z)).line_height(px(13.*z)).text_color(rgb(0x62c7c7)).flex().items_center().truncate().cursor(CursorStyle::PointingHand).hover(|s|s.border_color(rgb(0x62c7c7))).child(format!("WHEN · {label}"))
        .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation()).on_click(cx.listener(move|this,_,w,cx|{cx.stop_propagation();this.selected=Some(id.clone());this.source(path.clone(),line,w,cx);cx.notify();})));
      }
      if let Some(confirmation)=&card.meaning.confirmation{
       let path=card.source.clone();let line=confirmation.line;let id=card.id.clone();
       tags=tags.child(div().id(("card-confirmation",i)).h(px(18.*z)).px(px(6.*z)).rounded(px(4.*z)).bg(visual::tint(WARNING,0.14)).border_1().border_color(visual::tint(WARNING,0.32)).text_size(px(9.*z)).line_height(px(13.*z)).text_color(rgb(WARNING)).flex().items_center().cursor(CursorStyle::PointingHand).hover(|s|s.border_color(rgb(WARNING))).child("CONFIRM")
        .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation()).on_click(cx.listener(move|this,_,w,cx|{cx.stop_propagation();this.selected=Some(id.clone());this.source(path.clone(),line,w,cx);cx.notify();})));
      }tags
     }))
     .children((!compact).then(||{
      let mut io=div().flex_none().flex().flex_col().gap(px(2.*z));
      for (label,value)in [("IN",card.meaning.input.as_ref()),("OUT",card.meaning.output.as_ref())]{if let Some(value)=value{
       let path=card.source.clone();let line=value.line;let id=card.id.clone();
       io=io.child(div().id(SharedString::from(format!("card-io:{}:{label}",card.id))).h(px(16.*z)).overflow_hidden().font_family(MONO_FONT).text_size(px(9.5*z)).line_height(px(13.*z)).text_color(rgb(DIM)).truncate().child(format!("{label}  {}",value.text))
        .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation()).on_click(cx.listener(move|this,_,w,cx|{cx.stop_propagation();this.selected=Some(id.clone());this.source(path.clone(),line,w,cx);cx.notify();})));
      }}io
     }))
     .children((!compact).then_some(footer)))
    .on_mouse_down(MouseButton::Left,|_,_,cx|cx.stop_propagation())
    .on_click(cx.listener(move|this,event:&ClickEvent,w,cx|{
      this.selected=Some(select_id.clone());cx.notify();
      let opened=this.source(click_path.clone(),click_line,w,cx);
      if opened&&is_call&&event.click_count()>1{this.enter(&click_path,cx);}
    }));
   if let Some(file)=self.git.as_ref().and_then(|files|files.get(&card.source)){
    let change=if card.kind=="stage"{
     let next=self.diagram.cards.iter().filter(|c|c.kind=="stage"&&c.line>card.line).map(|c|c.line).min().unwrap_or(usize::MAX);
     match file.change{
      Some(crate::git_diff::Change::Added)=>file.change,
      _=>file.lines.iter().find(|&&(line,count,_)|line<next&&line.saturating_add(count.max(1))>card.line)
       .map(|&(line,count,c)|if c==crate::git_diff::Change::Added&&line<=card.line&&line.saturating_add(count)>card.line{c}else{crate::git_diff::Change::Modified})
     }
    }else{file.change};
    if let Some(change)=change{content=content.child(super::super::git_changes::outline(camera.x+px(card.x*z),camera.y+px(card.y*z),px(CARD_W*z),px(card.h*z),change));}
   }
   content=content.child(card_view);
   if runtime.is_some()&&!compact{
    let heading=if card.kind=="stage"{self.graph.as_ref().and_then(|g|g.flows.iter().find(|f|f.source==card.source)).and_then(|f|f.stages.iter().find(|s|s.line==card.line)).map(|s|s.title.clone()).unwrap_or_default()}else{String::new()};
    if let Some(value)=self.metrics.get(&(card.source.clone(),heading)){
     let left=card.kind=="call"&&card.x<600.;
     let width=px((222.*z).max(150.));
     let x=if left{camera.x+px(card.x*z)-width-px(16.)}else{camera.x+px((card.x+CARD_W)*z)+px(16.)};
     content=content.child(div().absolute().left(x).top(camera.y+px((card.y+14.)*z)).w(width)
      .flex().flex_col().gap(px(2.)).text_size(px((12.*z).max(9.))).line_height(px((16.*z).max(12.)))
      .children(["Time","Tokens","CTX"].into_iter().zip(value.lines()).map(|(label,value)|{
       div().flex().items_baseline().gap(px(8.)).whitespace_nowrap()
        .child(div().w(px((56.*z).max(40.))).flex_none().text_color(rgb(MUTED)).child(label))
        .child(div().flex_none().text_color(rgb(TEXT)).child(value.to_owned()))
      })));
    }
   }
  }
  if self.diagram.cards.is_empty(){content=content.child(div().size_full().flex().items_center().justify_center().text_color(rgb(MUTED)).child(crate::i18n::text("No SKILL.md entry found. Switch to References or open a Skill workspace.")));}
  let entry_roots:Vec<_>=self.graph.as_ref().map(|g|g.flows.iter().filter(|f|f.entry).collect()).unwrap_or_default();
  let catalog_l0_tokens:usize=entry_roots.iter().map(|r|r.frontmatter_tokens).sum();
  let mut nav_left=div().flex_1().flex().items_center().gap(px(8.)).min_w(px(0.)).overflow_hidden();
  if entry_roots.len()>1{
   let cat_color=if catalog_l0_tokens>1500{0xe06c75}else if catalog_l0_tokens>800{0xe5a54b}else{0x4ea1ff};
   nav_left=nav_left.child(div().flex_none().h(px(26.)).px(px(8.)).rounded(px(5.)).bg(visual::tint(cat_color,0.13)).border_1().border_color(visual::tint(cat_color,0.3)).font_family(MONO_FONT).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(cat_color)).flex().items_center().child(format!("∑{} skills · L0 {}",entry_roots.len(),fmt_tok(catalog_l0_tokens))));
   let mut root_tabs=div().id("flow-root-tabs").flex_1().min_w(px(0.)).flex().items_center().gap(px(5.)).overflow_x_scroll();
   for(i,root)in entry_roots.iter().enumerate(){
    let id=root.source.clone();
    let full_label:SharedString=format!("{}\n{} · {}",root.title,root.source,fmt_tok(root.total_tokens)).into();
    root_tabs=root_tabs.child(button(("flow-root",i),format!("{} ({})",root.title,fmt_tok(root.total_tokens)),Some(&id)==self.root.as_ref(),true).h(px(28.)).max_w(px(210.)).tooltip(move|_,cx|cx.new(|_|Hint(full_label.clone())).into()).on_click(cx.listener(move|this,_,_,cx|{this.root=Some(id.clone());this.selected=None;this.history.clear();this.center_pending=true;this.rebuild();cx.notify();})));
   }
   nav_left=nav_left.child(root_tabs).child(separator());
  }
  let mut trail=div().id("flow-breadcrumbs").flex_none().flex().items_center().gap(px(6.)).min_w(px(0.)).max_w(px(320.)).overflow_hidden();
  if !self.history.is_empty(){
   let last=self.history.len()-1;
   trail=trail.child(icon_button("flow-back",Icon::ArrowLeft,"Return to parent graph",false,true).w(px(26.)).h(px(26.)).on_click(cx.listener(move|this,_,_,cx|this.go_back(last,cx))));
  }
  for (i,location)in self.history.iter().enumerate(){
   let title=self.graph.as_ref().and_then(|g|g.flows.iter().find(|f|f.source==location.source)).map(|f|f.title.clone()).unwrap_or_else(||location.source.clone());
   trail=trail.child(button(("flow-crumb",i),title,false,true).h(px(26.)).max_w(px(160.)).on_click(cx.listener(move|this,_,_,cx|this.go_back(i,cx)))).child(caption("›"));
  }
  if let Some(f)=&current_flow{
   let base_flow=self.baseline.as_ref().and_then(|b|b.flows.get(&f.source));
   let base_tot=base_flow.and_then(|b|fmt_delta(f.total_tokens,b.total_tokens)).map(|(d,c)|(format!("BASE {d}"),c));
   let head_tot=self.git.as_ref().and_then(|files|files.get(&f.source)).and_then(|g|g.head_total_tokens).and_then(|h|fmt_delta(f.total_tokens,h)).map(|(d,c)|(format!("HEAD {d}"),c));
   let tot_delta=base_tot.or(head_tot);
   if entry_roots.len()<=1 || !self.history.is_empty() || tot_delta.is_some(){
    let badge_tip:SharedString=format!("{}\n{}",f.title,f.source).into();
    trail=trail.child(div().id("flow-active-skill-badge").h(px(28.)).max_w(px(280.)).flex().items_center().gap(px(7.)).px(px(10.)).rounded(px(6.)).bg(rgb(RAISED)).border_1().border_color(rgb(BORDER)).overflow_hidden()
     .tooltip(move|_,cx|cx.new(|_|Hint(badge_tip.clone())).into())
     .child(icon(Icon::Skill).size(px(13.)).flex_none().text_color(rgb(ACCENT)))
     .child(div().flex_1().min_w(px(0.)).truncate().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(TEXT)).child(f.title.clone()))
     .child(div().flex_none().font_family(MONO_FONT).text_size(px(11.5)).font_weight(FontWeight::MEDIUM).text_color(rgb(ACCENT)).child(fmt_tok(f.total_tokens)))
     .children(tot_delta.map(|(d,c)|div().flex_none().px(px(5.5)).py(px(1.)).rounded(px(999.)).bg(visual::tint(c,0.15)).font_family(MONO_FONT).text_size(px(10.5)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(c)).child(d))));
   }
  }
  nav_left=nav_left.child(trail);
  let header_strip=if let Some(f)=&current_flow{
   let l0_color=if f.frontmatter_tokens>250{0xe06c75}else if f.frontmatter_tokens>150{0xe5a54b}else{0x42b883};
   let l1_color=heat_color(f.body_tokens,true);
   let total_reach=(f.total_tokens+f.ref_tokens).max(1);
   let deferred_pct=((f.ref_tokens as f32/total_reach as f32)*100.).round() as usize;
   let base_flow=self.baseline.as_ref().and_then(|b|b.flows.get(&f.source));
   let git_file=self.git.as_ref().and_then(|files|files.get(&f.source));
   let l0_delta=base_flow.and_then(|b|fmt_delta(f.frontmatter_tokens,b.frontmatter_tokens)).or_else(||git_file.and_then(|g|g.head_frontmatter_tokens).and_then(|h|fmt_delta(f.frontmatter_tokens,h)));
   let l1_delta=base_flow.and_then(|b|fmt_delta(f.body_tokens,b.body_tokens)).or_else(||git_file.and_then(|g|g.head_body_tokens).and_then(|h|fmt_delta(f.body_tokens,h)));
   let ref_delta=base_flow.and_then(|b|{let diff=f.ref_files as isize-b.ref_files as isize;if diff==0{None}else{Some((if diff>0{format!("+{diff}r")}else{format!("{diff}r")},if diff>0{0x42b883}else{0xe5a54b}))}});
   div().flex_none().h(px(42.)).px(px(14.)).bg(rgb(PANEL)).border_b_1().border_color(rgb(BORDER)).flex().items_center().justify_between().gap(px(12.))
    .child(nav_left)
    .child(div().flex_none().flex().items_center().gap(px(8.)).font_family(MONO_FONT).text_size(px(11.5))
     .child(div().flex_none().h(px(26.)).px(px(9.)).rounded(px(5.)).bg(visual::tint(l0_color,0.13)).border_1().border_color(visual::tint(l0_color,0.28)).text_color(rgb(l0_color)).font_weight(FontWeight::SEMIBOLD).flex().items_center().gap(px(5.))
      .child(format!("L0 {}",fmt_tok(f.frontmatter_tokens)))
      .children(l0_delta.map(|(d,c)|div().px(px(4.5)).rounded(px(999.)).bg(visual::tint(c,0.18)).text_size(px(10.)).text_color(rgb(c)).child(d))))
     .child(div().flex_none().h(px(26.)).px(px(9.)).rounded(px(5.)).bg(visual::tint(l1_color,0.13)).border_1().border_color(visual::tint(l1_color,0.28)).text_color(rgb(l1_color)).font_weight(FontWeight::SEMIBOLD).flex().items_center().gap(px(5.))
      .child(format!("L1·{}s {}",f.stages.len(),fmt_tok(f.body_tokens)))
      .children(l1_delta.map(|(d,c)|div().px(px(4.5)).rounded(px(999.)).bg(visual::tint(c,0.18)).text_size(px(10.)).text_color(rgb(c)).child(d))))
     .child(div().flex_none().h(px(26.)).px(px(9.)).rounded(px(5.)).bg(visual::tint(0x62c7c7,0.13)).border_1().border_color(visual::tint(0x62c7c7,0.28)).text_color(rgb(0x62c7c7)).font_weight(FontWeight::SEMIBOLD).flex().items_center().gap(px(5.))
      .child(format!("L2·{}r +{} ({deferred_pct}% lazy)",f.ref_files,fmt_num(f.ref_tokens)))
      .children(ref_delta.map(|(d,c)|div().px(px(4.5)).rounded(px(999.)).bg(visual::tint(c,0.18)).text_size(px(10.)).text_color(rgb(c)).child(d))))
     .child(div().w(px(1.)).h(px(16.)).bg(rgb(BORDER)))
     .child(div().flex_none().flex().items_center().gap(px(8.)).font_family(UI_FONT).text_size(px(11.5)).text_color(rgb(MUTED))
      .child(div().flex().items_center().gap(px(4.)).child(div().w(px(7.)).h(px(7.)).rounded(px(3.5)).bg(rgb(0x42b883))).child("Light"))
      .child(div().flex().items_center().gap(px(4.)).child(div().w(px(7.)).h(px(7.)).rounded(px(3.5)).bg(rgb(0x4ea1ff))).child("Normal"))
      .child(div().flex().items_center().gap(px(4.)).child(div().w(px(7.)).h(px(7.)).rounded(px(3.5)).bg(rgb(0xe5a54b))).child("Heavy"))
      .child(div().flex().items_center().gap(px(4.)).child(div().w(px(7.)).h(px(7.)).rounded(px(3.5)).bg(rgb(0xe06c75))).child("Bloated"))
      .child(div().id("flow-eval-pi").ml(px(4.)).h(px(26.)).px(px(9.)).rounded(px(999.)).bg(visual::tint(ACCENT,0.14)).border_1().border_color(visual::tint(ACCENT,0.38)).font_family(MONO_FONT).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(ACCENT)).flex().items_center().gap(px(5.)).cursor(CursorStyle::PointingHand).hover(|s|s.bg(visual::tint(ACCENT,0.25)).border_color(rgb(ACCENT)).text_color(rgb(TEXT)))
       .child(crate::i18n::text("▶ Eval with Pi"))
       .children(self.verdicts.get(&f.source).map(|v|{
        let (v_lbl,v_col)=match v.status{
         crate::baseline::EvalStatus::Passed=>("✓ PASS",0x42b883u32),
         crate::baseline::EvalStatus::Failed=>("× FAIL",0xe06c75u32),
         crate::baseline::EvalStatus::Inconclusive=>("◌ INCONCLUSIVE",0xe5a54bu32),
        };
        div().px(px(4.5)).rounded(px(999.)).bg(visual::tint(v_col,0.22)).text_size(px(10.)).text_color(rgb(v_col)).child(v_lbl)
       }))
       .on_click({let eval_src=f.source.clone();cx.listener(move|this,_,w,cx|{
        let s=eval_src.clone();
        let _=this.owner.update(cx,|studio,cx|studio.run_or_create_eval(s,w,cx));
       })}))))
  }else{
   div().flex_none().h(px(42.)).px(px(14.)).bg(rgb(PANEL)).border_b_1().border_color(rgb(BORDER)).flex().items_center().text_size(px(12.)).text_color(rgb(MUTED)).child(crate::i18n::text("Context Budget Map: inspect section token weights and progressive disclosure costs."))
  };
  let view=div().id("flow-camera").flex_1().min_h(px(0.)).relative().overflow_hidden().child(content)
   .on_mouse_down(MouseButton::Left,cx.listener(|this,_,_,cx|{this.selected=None;cx.notify();}))
   .on_mouse_down(MouseButton::Right,cx.listener(|this,e:&MouseDownEvent,w,cx|{this.pan=Some((e.position,this.camera));w.prevent_default();cx.stop_propagation();cx.notify();}))
   .on_mouse_move(cx.listener(|this,e:&MouseMoveEvent,_,cx|{if e.pressed_button==Some(MouseButton::Right){if let Some((start,offset))=this.pan{this.camera=pan_offset(offset,e.position-start);cx.notify();}}else if this.pan.take().is_some(){cx.notify();}}))
   .on_mouse_up(MouseButton::Right,cx.listener(|this,_,_,cx|{if this.pan.take().is_some(){cx.notify();}})).on_mouse_up_out(MouseButton::Right,cx.listener(|this,_,_,cx|{if this.pan.take().is_some(){cx.notify();}}))
   .on_scroll_wheel(cx.listener(|this,e:&ScrollWheelEvent,w,cx|{w.prevent_default();cx.stop_propagation();if this.pan.is_none(){let anchor=e.position-this.bounds.get().origin;this.zoom_at(wheel_zoom(this.zoom,f32::from(e.delta.pixel_delta(px(20.)).y)),anchor,cx);}}))
   .child(div().absolute().bottom(px(14.)).left(px(14.)).flex().items_center().gap(px(4.)).p(px(4.)).rounded(px(7.)).bg(rgb(PANEL)).border_1().border_color(rgb(BORDER)).occlude()
    .child(icon_button("flow-home",Icon::Skill,"Return to main axis",false,true).on_click(cx.listener(|this,_,_,cx|{this.center_pending=true;cx.notify();})))
    .child(icon_button("flow-fit",Icon::Focus,"Fit all flow nodes",false,true).on_click(cx.listener(|this,_,_,cx|this.fit(cx))))
    .child(caption(format!("{:.0}%",z*100.))));
  div().size_full().flex().flex_col().bg(rgb(CANVAS))
   .child(header_strip)
   .child(view)
 }
}
#[cfg(test)]
mod stage_trace_tests{
 use super::{Diagram, Connection, State, HashMap};
 #[test]
 fn stage_highlights_require_unique_call_evidence(){
  let graph=crate::core::open_workspace(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/skillrider-smoke").as_path()).unwrap();
  let root=graph.flows.iter().find(|flow|flow.entry).unwrap();
  let mut diagram=Diagram::build(&graph.flows,root);
  let observed=HashMap::from([("SKILL.md".into(),State::Done),("references/checklist.md".into(),State::Done),("references/nested.md".into(),State::Running),("references/error-target.md".into(),State::Failed)]);
  let stage:Vec<_>=diagram.cards.iter().enumerate().filter_map(|(i,c)|(c.kind=="stage").then_some(i)).collect();
  let states=diagram.stage_trace(&observed);
  assert_eq!(stage.iter().map(|i|states.get(i).copied()).collect::<Vec<_>>(),vec![Some(State::Done),Some(State::Running),Some(State::Failed),None,None,None]);
  let target=diagram.edges.iter().find(|edge|edge.side&&edge.from==stage[0]).unwrap().to;
  diagram.edges.push(Connection{from:stage[3],to:target,side:true});
  let states=diagram.stage_trace(&observed);
  assert!(!states.contains_key(&stage[0])&&!states.contains_key(&stage[3]));
 }
}

#[cfg(test)]mod tests{
 use super::*;
 fn flows()->Vec<Flow>{
  let call=|target:&str|crate::flow::Call{target:target.into(),title:target.into(),line:4,tool:false};
  let root=Flow{source:"SKILL.md".into(),title:"主技能".into(),entry:true,meaning:Default::default(),stages:vec![crate::flow::Stage{title:"Step 1".into(),line:2,summary:String::new(),meaning:Default::default(),calls:vec![call("a.md"),call("b.md")],..Default::default()},crate::flow::Stage{title:"Step 2".into(),line:8,summary:String::new(),meaning:Default::default(),calls:vec![call("a.md")],..Default::default()}],..Default::default()};
  let child=Flow{source:"a.md".into(),title:"A".into(),entry:false,meaning:Default::default(),stages:vec![crate::flow::Stage{title:"子流程检查".into(),line:16,summary:String::new(),meaning:Default::default(),calls:vec![call("SKILL.md")],..Default::default()}],..Default::default()};
  vec![root,child]
 }
 #[::core::prelude::v1::test]fn axis_and_calls_do_not_embed_child_stages(){
  let flows=flows();let root=Diagram::build(&flows,&flows[0]);
  let stages:Vec<_>=root.cards.iter().filter(|n|n.kind=="stage").collect();assert_eq!(stages[0].x,stages[1].x);assert!(stages[1].y>stages[0].y);
  let calls:Vec<_>=root.cards.iter().filter(|n|n.kind=="call").collect();assert!(calls[0].x<600.&&calls[1].x>600.);assert_ne!(calls[0].id,calls[2].id);
  assert!(!root.cards.iter().any(|n|n.title=="子流程检查"));
  let child=Diagram::build(&flows,&flows[1]);assert!(child.cards.iter().any(|n|n.title=="子流程检查"&&n.source=="a.md"&&n.line==16));
  assert!(has_flow(&flows,Some("a.md")),"a child remains a valid graph after refresh");
 }
 #[::core::prelude::v1::test]fn inherited_conditions_retain_the_caller_source(){
  let mut flows=flows();flows[0].stages[0].meaning.condition=Some(crate::meaning::Excerpt{text:"用户批准后".into(),line:12});
  let graph=Diagram::build(&flows,&flows[0]);let call=graph.cards.iter().find(|c|c.kind=="call").unwrap();
  assert_eq!(call.context_source.as_deref(),Some("SKILL.md"));assert_eq!(call.meaning.condition.as_ref().unwrap().line,12);
  let stages:Vec<_>=graph.cards.iter().filter(|c|c.kind=="stage").collect();assert!(stages[1].y>=stages[0].y+stages[0].h);
 }
 #[::core::prelude::v1::test]fn breadcrumb_restores_camera_and_truncates_descendants(){
  let a=Location{source:"a".into(),camera:point(px(-234.),px(456.)),zoom:1.3,selected:Some("a/stage/1".into())};
  let b=Location{source:"b".into(),camera:point(px(100.),px(-500.)),zoom:0.5,selected:None};
  let mut history=vec![a.clone(),b.clone()];
  assert_eq!(restore(&mut history,1),Some(b));assert_eq!(history,vec![a.clone()]);
  assert_eq!(restore(&mut history,0),Some(a));assert!(history.is_empty());assert!(restore(&mut history,0).is_none());
 }
}
