// Deterministic, presentation-only CSS mapping for base semantic flow layouts.
// Rust owns validation and editing; this is not a Compose layout solver.
import type {CSSProperties} from "react";
export type Size = {mode:"auto"}|{mode:"fixed";value:number}|{mode:"fill";fraction?:number};
export type Cross = "start"|"center"|"end";
export type Arrangement = "start"|"center"|"end"|"spaceBetween"|"spaceAround"|"spaceEvenly";
export type Element = {type:string;kind?:string;spacing?:number;arrangement?:Arrangement;alignment?:Cross;wrap?:boolean;[key:string]:unknown};
export type Layout = {width?:Size;height?:Size;minWidth?:number;maxWidth?:number;minHeight?:number;maxHeight?:number;aspectRatio?:number;padding?:{top?:number;end?:number;bottom?:number;start?:number};weight?:number;crossAlign?:Cross;visibility?:"visible"|"hidden"|"collapsed";clip?:boolean;zIndex?:number;[key:string]:unknown};
export type PreviewNode = {id?:string;element:Element;layout?:Layout;children?:PreviewNode[];responsive?:unknown[];bindings?:unknown[];style?:string;events?:unknown[];properties?:Record<string,unknown>};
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
  if(!isFlow(n.element)&&n.element.type!=="component"&&n.element.type!=="absolute")issues.push("Unsupported container / instance: "+n.element.type);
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
export function computePreviewBounds(root:PreviewNode,viewportWidth:number,viewportHeight:number):BoxBounds[]{
  if(!positive(viewportWidth)||!positive(viewportHeight))throw new Error("Viewport dimensions must be positive");
  const out:BoxBounds[]=[];
  const walk=(node:PreviewNode,x:number,y:number,w:number,h:number,clipRect:{x:number;y:number;r:number;b:number},parentId:string|null,childOrder:number)=>{
    const l=node.layout??{},e=node.element;
    if(l.visibility==="collapsed")return;
    if(e.type!=="column"&&e.type!=="row"&&e.type!=="box"&&e.type!=="absolute"&&e.type!=="component"){
      throw new Error(`Unsupported element type '${e.type}' for layout parity`);
    }
    if(isFlow(e)&&e.wrap)throw new Error(`Wrapped flow '${e.type}' is unsupported in this parity slice`);
    const cw=Math.max(0,Math.min(x+w,clipRect.r)-Math.max(x,clipRect.x));
    const ch=Math.max(0,Math.min(y+h,clipRect.b)-Math.max(y,clipRect.y));
    const id=node.id??`anon-${out.length}`;
    out.push({id,x,y,width:w,height:h,clippedWidth:cw,clippedHeight:ch,visibility:l.visibility==="hidden"?"hidden":"visible",clip:Boolean(l.clip),zIndex:typeof l.zIndex==="number"&&Number.isSafeInteger(l.zIndex)?l.zIndex:0,parentId,childOrder});
    const nextClip=l.clip?{x:Math.max(clipRect.x,x),y:Math.max(clipRect.y,y),r:Math.min(clipRect.r,x+w),b:Math.min(clipRect.b,y+h)}:clipRect;
    const pt=number(l.padding?.top)?l.padding!.top!:0,pe=number(l.padding?.end)?l.padding!.end!:0;
    const pb=number(l.padding?.bottom)?l.padding!.bottom!:0,ps=number(l.padding?.start)?l.padding!.start!:0;
    const innerX=x+ps,innerY=y+pt,innerW=Math.max(0,w-ps-pe),innerH=Math.max(0,h-pt-pb);
    const active=(node.children??[]).filter(c=>(c.layout?.visibility??"visible")!=="collapsed");
    if(e.type==="absolute"){
      active.forEach((child,idx)=>{
        const cl=child.layout??{};
        const pos=cl.position as {x?:number;y?:number}|undefined;
        const cx=innerX+(typeof pos?.x==="number"&&Number.isFinite(pos.x)?pos.x:0);
        const cy=innerY+(typeof pos?.y==="number"&&Number.isFinite(pos.y)?pos.y:0);
        const childW=resolveSize(cl.width,innerW,cl.minWidth,cl.maxWidth,0);
        const childH=resolveSize(cl.height,innerH,cl.minHeight,cl.maxHeight,0);
        walk(child,cx,cy,childW,childH,nextClip,id,idx);
      });
      return;
    }
    if(e.type==="box"){
      active.forEach((child,idx)=>{
        const cl=child.layout??{};
        const childW=resolveSize(cl.width,innerW,cl.minWidth,cl.maxWidth,0);
        const childH=resolveSize(cl.height,innerH,cl.minHeight,cl.maxHeight,0);
        const [ox,oy]=boxAlignOffset(typeof e.contentAlignment==="string"?e.contentAlignment:undefined,innerW,innerH,childW,childH);
        walk(child,innerX+ox,innerY+oy,childW,childH,nextClip,id,idx);
      });
      return;
    }
    if(isFlow(e)){
      const isRow=e.type==="row";
      const mainAvail=isRow?innerW:innerH,crossAvail=isRow?innerH:innerW;
      const arr=e.arrangement??"start";
      const gap=arr.startsWith("space")?0:number(e.spacing)?e.spacing:0;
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
        walk(child,cx,cy,isRow?cm:cc,isRow?cc:cm,nextClip,id,idx);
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
