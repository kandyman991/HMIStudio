// Deterministic, presentation-only CSS mapping for base semantic flow layouts.
// Rust owns validation and editing; this is not a Compose layout solver.
import type {CSSProperties} from "react";
export type Size = {mode:"auto"}|{mode:"fixed";value:number}|{mode:"fill";fraction?:number};
export type Cross = "start"|"center"|"end";
export type Arrangement = "start"|"center"|"end"|"spaceBetween"|"spaceAround"|"spaceEvenly";
export type Track = {mode:"auto"}|{mode:"fixed";value:number}|{mode:"fraction";weight?:number};
export type GridCell = {column:number;row:number;columnSpan?:number;rowSpan?:number};
export type Element = {type:string;kind?:string;spacing?:number;arrangement?:Arrangement;alignment?:Cross;wrap?:boolean;columns?:Track[];rows?:Track[];columnGap?:number;rowGap?:number;direction?:"vertical"|"horizontal"|"both";definition?:string;[key:string]:unknown};
export type Layout = {width?:Size;height?:Size;minWidth?:number;maxWidth?:number;minHeight?:number;maxHeight?:number;aspectRatio?:number;padding?:{top?:number;end?:number;bottom?:number;start?:number};weight?:number;crossAlign?:Cross;visibility?:"visible"|"hidden"|"collapsed";clip?:boolean;zIndex?:number;gridCell?:GridCell;[key:string]:unknown};
export type PreviewNode = {id?:string;element:Element;layout?:Layout;children?:PreviewNode[];responsive?:unknown[];bindings?:unknown[];style?:string;events?:unknown[];properties?:Record<string,unknown>};
export type ComponentDefinition = {id:string;name?:string;root:PreviewNode};
export type BoxBounds = {id:string;x:number;y:number;width:number;height:number;clippedWidth:number;clippedHeight:number;visibility:"visible"|"hidden";clip:boolean;zIndex:number;parentId:string|null;childOrder:number};
const number=(n:unknown):n is number=>typeof n==="number"&&Number.isFinite(n)&&n>=0;
const positive=(n:unknown):n is number=>number(n)&&n>0;
const cross=(a:Cross|undefined)=>a==="center"?"center":a==="end"?"flex-end":"flex-start";
const arrangement=(a:Arrangement|undefined)=>a==="spaceBetween"?"space-between":a==="spaceAround"?"space-around":a==="spaceEvenly"?"space-evenly":cross(a as Cross|undefined);
export const isFlow=(e:Element)=>e.type==="row"||e.type==="column";
export function sizeCss(s:Size|undefined):string|number{
  if(s?.mode==="fixed"&&number(s.value))return s.value;
  if(s?.mode==="fill"){const f=s.fraction??1;if(positive(f)&&f<=1)return (f*100)+"%";}
  return "auto";
}
export function nodeStyle(n:PreviewNode,parent?:Element):CSSProperties{
  const l=n.layout??{},e=n.element;
  const st:CSSProperties={boxSizing:"border-box",width:sizeCss(l.width),height:sizeCss(l.height),
    minWidth:number(l.minWidth)?l.minWidth:0,minHeight:number(l.minHeight)?l.minHeight:0,
    maxWidth:number(l.maxWidth)?l.maxWidth:undefined,maxHeight:number(l.maxHeight)?l.maxHeight:undefined,
    aspectRatio:positive(l.aspectRatio)?l.aspectRatio:undefined,
    paddingTop:number(l.padding?.top)?l.padding.top:0,paddingRight:number(l.padding?.end)?l.padding.end:0,
    paddingBottom:number(l.padding?.bottom)?l.padding.bottom:0,paddingLeft:number(l.padding?.start)?l.padding.start:0,
    flexShrink:0,position:"relative",overflow:l.clip?"hidden":"visible",
    visibility:l.visibility==="hidden"?"hidden":undefined,pointerEvents:l.visibility==="hidden"?"none":undefined,zIndex:typeof l.zIndex==="number"&&Number.isSafeInteger(l.zIndex)?l.zIndex:undefined};
  if(l.visibility==="collapsed"){st.display="none";return st;}
  if(parent&&isFlow(parent)){
    if(l.crossAlign)st.alignSelf=cross(l.crossAlign);
    if(positive(l.weight)){st.flexGrow=l.weight;st.flexBasis=0;st.flexShrink=1;}
  }
  if(parent?.type==="absolute"){
    const pos=l.position as {x?:unknown;y?:unknown}|undefined;
    st.position="absolute";
    st.left=typeof pos?.x==="number"&&Number.isFinite(pos.x)?pos.x:0;
    st.top=typeof pos?.y==="number"&&Number.isFinite(pos.y)?pos.y:0;
  }
  if(e.type==="box"){
    const alignment=typeof e.contentAlignment==="string"?e.contentAlignment:"topStart";
    st.display="grid";
    st.gridTemplateColumns="minmax(0, 1fr)";
    st.gridTemplateRows="minmax(0, 1fr)";
    st.alignItems=alignment.startsWith("bottom")?"end":alignment.startsWith("center")?"center":"start";
    st.justifyItems=alignment==="center"||alignment.endsWith("Center")?"center":alignment.endsWith("End")?"end":"start";
  }
  if(parent?.type==="box"){st.gridArea="1 / 1";}
  if(e.type==="grid"){
    const trackCss=(t:Track)=>t.mode==="fixed"&&number(t.value)?`${t.value}px`:t.mode==="fraction"?`minmax(0, ${positive(t.weight)?t.weight:1}fr)`:"max-content";
    st.display="grid";
    st.gridTemplateColumns=(e.columns??[]).map(trackCss).join(" ")||"minmax(0, 1fr)";
    st.gridTemplateRows=(e.rows??[]).map(trackCss).join(" ")||"auto";
    st.columnGap=number(e.columnGap)?e.columnGap:0;
    st.rowGap=number(e.rowGap)?e.rowGap:0;
  }
  if(parent?.type==="grid"&&l.gridCell){
    const c=Math.max(0,Math.floor(l.gridCell.column))+1;
    const r=Math.max(0,Math.floor(l.gridCell.row))+1;
    const cs=Math.max(1,Math.floor(l.gridCell.columnSpan??1));
    const rs=Math.max(1,Math.floor(l.gridCell.rowSpan??1));
    st.gridColumn=`${c} / span ${cs}`;
    st.gridRow=`${r} / span ${rs}`;
  }
  if(e.type==="scroll"){
    const dir=e.direction??"vertical";
    st.display="flex";st.flexDirection=dir==="horizontal"?"row":"column";
    st.overflowX=dir==="horizontal"||dir==="both"?"auto":"hidden";
    st.overflowY=dir==="vertical"||dir==="both"?"auto":"hidden";
    st.scrollbarWidth="none";
  }
  if(isFlow(e)){
    st.display="flex";st.flexDirection=e.type==="row"?"row":"column";
    st.flexWrap=e.wrap?"wrap":"nowrap";st.alignContent="flex-start";st.alignItems=cross(e.alignment);
    st.justifyContent=arrangement(e.arrangement);
    st.gap=typeof e.arrangement==="string"&&e.arrangement.startsWith("space")?0:number(e.spacing)?e.spacing:0;
  }
  return st;
}
export function previewLimit(n:PreviewNode):string[]{
  const issues:string[]=[];
  if(!isFlow(n.element)&&!["component","absolute","box","grid","scroll","instance"].includes(n.element.type))issues.push("Unsupported container / instance: "+n.element.type);
  if(n.element.type==="component"&&!["text","button","gauge","line","arrow","polygon","textInput","dropDown"].includes(n.element.kind??""))issues.push("Static placeholder: "+(n.element.kind??"component"));
  if(n.responsive?.length)issues.push("Responsive overrides not applied");
  if(n.bindings?.length)issues.push("Live bindings not evaluated");
  if(n.style)issues.push("Named style not applied");
  if(n.events?.length)issues.push("Events not executed");
  if(n.properties?.text!==undefined&&typeof n.properties.text!=="string")issues.push("Localized or nonliteral text not resolved");
  return issues;
}
export function parseFixed(value:string):number|undefined{
  if(!/^(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(value.trim()))return undefined;
  const n=Number(value);
  return number(n)?n:undefined;
}

// Presentation only. Reserve space for the two rulers and the editor chrome;
// the logical artboard stays 800 × 480 dp regardless of display zoom.
export const PREVIEW_WIDTH=826, PREVIEW_HEIGHT=502;
export function fitPreview(width:number,height:number):number{
  if(!positive(width)||!positive(height))return 1;
  return Math.max(.25,Math.min(1,Math.floor(100*Math.min(Math.max(0,width-32)/PREVIEW_WIDTH,Math.max(0,height-94)/PREVIEW_HEIGHT))/100));
}
export function changeZoom(current:number,delta:number):number{
  return Math.max(.25,Math.min(2,Math.round((current+delta)*100)/100));
}

// Deterministic preview layout-box solver matching nodeStyle semantics for
// differential comparison against the Compose runtime (REUSE-04 P2).
const clampRange=(v:number,min?:number,max?:number)=>{
  let out=v;
  if(number(min)&&out<min)out=min;
  if(number(max)&&out>max)out=max;
  return Math.max(0,out);
};
const resolveSize=(s:Size|undefined,avail:number,min?:number,max?:number,fallback=0)=>{
  let v=fallback;
  if(s?.mode==="fixed"&&number(s.value))v=s.value;
  else if(s?.mode==="fill"){const f=s.fraction??1;v=positive(f)&&f<=1?avail*f:avail;}
  return clampRange(v,min,max);
};
const boxAlignOffset=(align:string|undefined,innerW:number,innerH:number,childW:number,childH:number):[number,number]=>{
  const a=align??"topStart";
  const x=a.endsWith("Center")||a==="center"?(innerW-childW)/2:a.endsWith("End")?innerW-childW:0;
  const y=a.startsWith("center")?(innerH-childH)/2:a.startsWith("bottom")?innerH-childH:0;
  return [x,y];
};
// The deterministic preview can use explicit child sizes, but cannot
// measure rendered text and other intrinsic content; the editor DOM does.
const resolveTracks=(tracks:Track[],avail:number,gap:number,cells:{start:number;span:number;size:number}[]):number[]=>{
  if(tracks.length===0)return [avail];
  const sizes=tracks.map(t=>t.mode==="fixed"&&number(t.value)?t.value:0);
  for(const {start,span,size} of [...cells].sort((a,b)=>a.span-b.span)){
    const indexes=Array.from({length:span},(_,i)=>start+i);
    const autos=indexes.filter(i=>tracks[i]?.mode==="auto");
    if(!autos.length||indexes.some(i=>tracks[i]?.mode==="fraction"))continue;
    const occupied=indexes.reduce((sum,i)=>sum+(sizes[i]??0),0)+gap*(span-1);
    const increase=Math.max(0,Math.min(size,avail)-occupied)/autos.length;
    for(const i of autos)sizes[i]+=increase;
  }
  const weights=tracks.map(t=>t.mode==="fraction"?(positive(t.weight)?t.weight:1):0);
  const weight=weights.reduce((a,b)=>a+b,0);
  const rem=Math.max(0,avail-gap*(tracks.length-1)-sizes.reduce((a,b)=>a+b,0));
  return sizes.map((size,i)=>weights[i]>0?rem*weights[i]/weight:size);
};
export function computePreviewBounds(root:PreviewNode,viewportWidth:number,viewportHeight:number,components:ComponentDefinition[]=[]):BoxBounds[]{
  if(!positive(viewportWidth)||!positive(viewportHeight))throw new Error("Viewport dimensions must be positive");
  const compMap=new Map<string,ComponentDefinition>(components.map(c=>[c.id,c]));
  const out:BoxBounds[]=[];
  const walk=(node:PreviewNode,x:number,y:number,w:number,h:number,clipRect:{x:number;y:number;r:number;b:number},parentId:string|null,childOrder:number,idPrefix="",depth=0)=>{
    if(depth>16)throw new Error("Maximum instance nesting depth exceeded");
    const l=node.layout??{},e=node.element;
    if(l.visibility==="collapsed")return;
    if(!["column","row","box","absolute","grid","scroll","instance","component"].includes(e.type)){
      throw new Error(`Unsupported element type '${e.type}' for layout parity`);
    }
    const cw=Math.max(0,Math.min(x+w,clipRect.r)-Math.max(x,clipRect.x));
    const ch=Math.max(0,Math.min(y+h,clipRect.b)-Math.max(y,clipRect.y));
    const rawId=node.id??`anon-${out.length}`;
    const id=idPrefix?`${idPrefix}/${rawId}`:rawId;
    out.push({id,x,y,width:w,height:h,clippedWidth:cw,clippedHeight:ch,visibility:l.visibility==="hidden"?"hidden":"visible",clip:Boolean(l.clip||e.type==="scroll"),zIndex:typeof l.zIndex==="number"&&Number.isSafeInteger(l.zIndex)?l.zIndex:0,parentId,childOrder});
    const clips=Boolean(l.clip||e.type==="scroll");
    const nextClip=clips?{x:Math.max(clipRect.x,x),y:Math.max(clipRect.y,y),r:Math.min(clipRect.r,x+w),b:Math.min(clipRect.b,y+h)}:clipRect;
    const pt=number(l.padding?.top)?l.padding!.top!:0,pe=number(l.padding?.end)?l.padding!.end!:0;
    const pb=number(l.padding?.bottom)?l.padding!.bottom!:0,ps=number(l.padding?.start)?l.padding!.start!:0;
    const innerX=x+ps,innerY=y+pt,innerW=Math.max(0,w-ps-pe),innerH=Math.max(0,h-pt-pb);
    const active=(node.children??[]).filter(c=>(c.layout?.visibility??"visible")!=="collapsed");
    if(e.type==="instance"){
      const defId=typeof e.definition==="string"?e.definition:"";
      const def=compMap.get(defId);
      if(!def)throw new Error(`Unknown component definition '${defId}'`);
      const dl=def.root.layout??{};
      const dw=resolveSize(dl.width,innerW,dl.minWidth,dl.maxWidth,innerW);
      const dh=resolveSize(dl.height,innerH,dl.minHeight,dl.maxHeight,innerH);
      walk(def.root,innerX,innerY,dw,dh,nextClip,id,0,id,depth+1);
      return;
    }
    if(e.type==="grid"){
      const colGap=number(e.columnGap)?e.columnGap:0,rowGap=number(e.rowGap)?e.rowGap:0;
      const ncol=Math.max(1,e.columns?.length??0),nrow=Math.max(1,e.rows?.length??0);
      const placements=active.map((child,idx)=>{
        const cell=child.layout?.gridCell??{column:idx%ncol,row:Math.floor(idx/ncol)};
        const column=Math.max(0,Math.min(ncol-1,Math.floor(cell.column)));
        const row=Math.max(0,Math.min(nrow-1,Math.floor(cell.row)));
        return {column,row,columnSpan:Math.max(1,Math.min(ncol-column,Math.floor(cell.columnSpan??1))),
          rowSpan:Math.max(1,Math.min(nrow-row,Math.floor(cell.rowSpan??1)))};
      });
      const intrinsic=(l:Layout,axis:"width"|"height")=>{
        const size=l[axis],min=axis==="width"?l.minWidth:l.minHeight,max=axis==="width"?l.maxWidth:l.maxHeight;
        return resolveSize(size?.mode==="fixed"?size:undefined,0,min,max,0);
      };
      const cols=resolveTracks(e.columns??[],innerW,colGap,placements.map((p,i)=>({
        start:p.column,span:p.columnSpan,size:intrinsic(active[i].layout??{},"width")
      })));
      const rows=resolveTracks(e.rows??[],innerH,rowGap,placements.map((p,i)=>({
        start:p.row,span:p.rowSpan,size:intrinsic(active[i].layout??{},"height")
      })));
      const colOffsets:number[]=[];
      let ox=0;for(const cwTrack of cols){colOffsets.push(ox);ox+=cwTrack+colGap;}
      const rowOffsets:number[]=[];
      let oy=0;for(const rhTrack of rows){rowOffsets.push(oy);oy+=rhTrack+rowGap;}
      active.forEach((child,idx)=>{
        const cl=child.layout??{};
        const {column:c0,row:r0,columnSpan:cs,rowSpan:rs}=placements[idx];
        let cellW=0;for(let k=0;k<cs;k++)cellW+=cols[c0+k]+(k>0?colGap:0);
        let cellH=0;for(let k=0;k<rs;k++)cellH+=rows[r0+k]+(k>0?rowGap:0);
        const childW=resolveSize(cl.width,cellW,cl.minWidth,cl.maxWidth,cellW);
        const childH=resolveSize(cl.height,cellH,cl.minHeight,cl.maxHeight,cellH);
        walk(child,innerX+colOffsets[c0],innerY+rowOffsets[r0],childW,childH,nextClip,id,idx,idPrefix,depth);
      });
      return;
    }
    if(e.type==="scroll"){
      const dir=e.direction??"vertical";
      const isHoriz=dir==="horizontal";
      let cursor=0;
      active.forEach((child,idx)=>{
        const cl=child.layout??{};
        const childW=resolveSize(cl.width,innerW,cl.minWidth,cl.maxWidth,innerW);
        const childH=resolveSize(cl.height,innerH,cl.minHeight,cl.maxHeight,innerH);
        const cx=isHoriz?innerX+cursor:innerX;
        const cy=isHoriz?innerY:innerY+cursor;
        walk(child,cx,cy,childW,childH,nextClip,id,idx,idPrefix,depth);
        cursor+=isHoriz?childW:childH;
      });
      return;
    }
    if(e.type==="absolute"){
      active.forEach((child,idx)=>{
        const cl=child.layout??{};
        const pos=cl.position as {x?:number;y?:number}|undefined;
        const cx=innerX+(typeof pos?.x==="number"&&Number.isFinite(pos.x)?pos.x:0);
        const cy=innerY+(typeof pos?.y==="number"&&Number.isFinite(pos.y)?pos.y:0);
        const childW=resolveSize(cl.width,innerW,cl.minWidth,cl.maxWidth,0);
        const childH=resolveSize(cl.height,innerH,cl.minHeight,cl.maxHeight,0);
        walk(child,cx,cy,childW,childH,nextClip,id,idx,idPrefix,depth);
      });
      return;
    }
    if(e.type==="box"){
      active.forEach((child,idx)=>{
        const cl=child.layout??{};
        const childW=resolveSize(cl.width,innerW,cl.minWidth,cl.maxWidth,0);
        const childH=resolveSize(cl.height,innerH,cl.minHeight,cl.maxHeight,0);
        const [ox,oy]=boxAlignOffset(typeof e.contentAlignment==="string"?e.contentAlignment:undefined,innerW,innerH,childW,childH);
        walk(child,innerX+ox,innerY+oy,childW,childH,nextClip,id,idx,idPrefix,depth);
      });
      return;
    }
    if(isFlow(e)){
      const isRow=e.type==="row";
      const mainAvail=isRow?innerW:innerH,crossAvail=isRow?innerH:innerW;
      const arr=e.arrangement??"start";
      const gap=arr.startsWith("space")?0:number(e.spacing)?e.spacing:0;
      if(e.wrap){
        const lines:{idx:number;main:number;cross:number}[][]=[];
        let used=0;
        active.forEach((child,idx)=>{
          const cl=child.layout??{};
          const cm=isRow?resolveSize(cl.width,mainAvail,cl.minWidth,cl.maxWidth,0):resolveSize(cl.height,mainAvail,cl.minHeight,cl.maxHeight,0);
          const cc=isRow?resolveSize(cl.height,crossAvail,cl.minHeight,cl.maxHeight,0):resolveSize(cl.width,crossAvail,cl.minWidth,cl.maxWidth,0);
          if(!lines.length||(lines.at(-1)!.length>0&&used+gap+cm>mainAvail+0.001)){
            lines.push([]);used=0;
          }
          const line=lines.at(-1)!;
          used+=cm+(line.length?gap:0);
          line.push({idx,main:cm,cross:cc});
        });
        let crossCur=0;
        for(const line of lines){
          const n=line.length;
          const lineCross=Math.max(...line.map(c=>c.cross));
          const free=Math.max(0,mainAvail-line.reduce((sum,c)=>sum+c.main,0)-gap*(n-1));
          let cursor=arr==="center"?free/2:arr==="end"?free:arr==="spaceAround"?free/(2*n):arr==="spaceEvenly"?free/(n+1):0;
          const step=arr==="spaceBetween"&&n>1?free/(n-1):arr==="spaceAround"?free/n:arr==="spaceEvenly"?free/(n+1):gap;
          for(const {idx,main,cross} of line){
            const align=active[idx].layout?.crossAlign??e.alignment??"start";
            const offset=align==="center"?(lineCross-cross)/2:align==="end"?lineCross-cross:0;
            const x=isRow?innerX+cursor:innerX+crossCur+offset;
            const y=isRow?innerY+crossCur+offset:innerY+cursor;
            walk(active[idx],x,y,isRow?main:cross,isRow?cross:main,nextClip,id,idx,idPrefix,depth);
            cursor+=main+step;
          }
          crossCur+=lineCross+gap;
        }
        return;
      }
      const totalGap=active.length>1?gap*(active.length-1):0;
      const weights=active.map(c=>positive(c.layout?.weight)?c.layout!.weight!:0);
      const totalWeight=weights.reduce((a,b)=>a+b,0);
      const baseMain=active.map((c,i)=>{
        if(weights[i]>0)return 0;
        const cl=c.layout??{};
        return isRow?resolveSize(cl.width,mainAvail,cl.minWidth,cl.maxWidth,0):resolveSize(cl.height,mainAvail,cl.minHeight,cl.maxHeight,0);
      });
      const fixedSum=baseMain.reduce((a,b)=>a+b,0);
      const remMain=Math.max(0,mainAvail-fixedSum-totalGap);
      const childMain=active.map((c,i)=>{
        const cl=c.layout??{};
        if(weights[i]>0){
          const share=totalWeight>0?remMain*(weights[i]/totalWeight):0;
          return isRow?clampRange(share,cl.minWidth,cl.maxWidth):clampRange(share,cl.minHeight,cl.maxHeight);
        }
        return baseMain[i];
      });
      const childCross=active.map(c=>{
        const cl=c.layout??{};
        return isRow?resolveSize(cl.height,crossAvail,cl.minHeight,cl.maxHeight,0):resolveSize(cl.width,crossAvail,cl.minWidth,cl.maxWidth,0);
      });
      const usedMain=childMain.reduce((a,b)=>a+b,0)+totalGap;
      const freeMain=Math.max(0,mainAvail-usedMain);
      let cursor=arr==="center"?freeMain/2:arr==="end"?freeMain:arr==="spaceAround"&&active.length>0?freeMain/(2*active.length):arr==="spaceEvenly"&&active.length>0?freeMain/(active.length+1):0;
      const stepGap=arr==="spaceBetween"&&active.length>1?freeMain/(active.length-1):arr==="spaceAround"&&active.length>0?freeMain/active.length:arr==="spaceEvenly"&&active.length>0?freeMain/(active.length+1):gap;
      active.forEach((child,idx)=>{
        const cl=child.layout??{};
        const align=cl.crossAlign??e.alignment??"start";
        const cm=childMain[idx],cc=childCross[idx];
        const crossOff=align==="center"?(crossAvail-cc)/2:align==="end"?crossAvail-cc:0;
        const cx=isRow?innerX+cursor:innerX+crossOff;
        const cy=isRow?innerY+crossOff:innerY+cursor;
        walk(child,cx,cy,isRow?cm:cc,isRow?cc:cm,nextClip,id,idx,idPrefix,depth);
        cursor+=cm+stepGap;
      });
    }
  };
  const rl=root.layout??{};
  const rw=resolveSize(rl.width,viewportWidth,rl.minWidth,rl.maxWidth,viewportWidth);
  const rh=resolveSize(rl.height,viewportHeight,rl.minHeight,rl.maxHeight,viewportHeight);
  walk(root,0,0,rw,rh,{x:0,y:0,r:viewportWidth,b:viewportHeight},null,0);
  return out;
}
