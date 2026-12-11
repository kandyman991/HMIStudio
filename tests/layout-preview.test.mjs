import {test} from "node:test";
import assert from "node:assert/strict";
import {nodeStyle,sizeCss,previewLimit,parseFixed,fitPreview,changeZoom,computePreviewBounds} from "../src/layout-preview.ts";
test("fixed, fill and intrinsic sizes map without coercion",()=>{
  assert.equal(sizeCss({mode:"fixed",value:0}),0);
  assert.equal(sizeCss({mode:"fill",fraction:0.5}),"50%");
  assert.equal(sizeCss({mode:"fill"}),"100%");
  assert.equal(sizeCss({mode:"auto"}),"auto");
  assert.equal(sizeCss({mode:"fixed",value:-1}),"auto");
  assert.equal(sizeCss({mode:"fill",fraction:2}),"auto");
});
test("flow arrangement, padding, constraints, wrap and weight are mapped",()=>{
  const s=nodeStyle({element:{type:"row",spacing:12,alignment:"end",arrangement:"spaceBetween",wrap:true},layout:{width:{mode:"fixed",value:240},minWidth:100,maxHeight:80,padding:{start:8},weight:2,crossAlign:"center",clip:true,aspectRatio:2}},{type:"column"});
  assert.equal(s.display,"flex");assert.equal(s.flexDirection,"row");assert.equal(s.gap,0);
  assert.equal(s.justifyContent,"space-between");assert.equal(s.alignItems,"flex-end");assert.equal(s.flexWrap,"wrap");assert.equal(s.alignContent,"flex-start");
  assert.equal(s.width,240);assert.equal(s.minWidth,100);assert.equal(s.maxHeight,80);assert.equal(s.paddingLeft,8);
  assert.equal(s.flexGrow,2);assert.equal(s.flexBasis,0);assert.equal(s.alignSelf,"center");assert.equal(s.overflow,"hidden");assert.equal(s.aspectRatio,2);
  assert.equal(nodeStyle({element:{type:"column",spacing:7}}).gap,7);
});
test("visibility and unsupported features are explicit",()=>{
  assert.equal(nodeStyle({element:{type:"row"},layout:{visibility:"collapsed"}}).display,"none");
  const hidden=nodeStyle({element:{type:"component"},layout:{visibility:"hidden"}});assert.equal(hidden.visibility,"hidden");assert.equal(hidden.pointerEvents,"none");
  assert.equal(previewLimit({element:{type:"grid"},responsive:[{}],bindings:[{}]}).length,2);
  assert.equal(previewLimit({element:{type:"unknownContainer"}}).length,1);
  assert.equal(previewLimit({element:{type:"component",kind:"text"}}).length,0);
  assert.equal(previewLimit({element:{type:"component",kind:"slider"}}).length,1);
});
test("numeric edits reject blank, negative and nonfinite values",()=>{
  for(const v of [""," ","-1","NaN","Infinity","abc","0x10","0b10"])assert.equal(parseFixed(v),undefined);
  assert.equal(parseFixed("0"),0);assert.equal(parseFixed("12.5"),12.5);
});

test("fit and zoom are bounded presentation scaling, not logical size changes",()=>{
  assert.equal(fitPreview(1000,700),1);
  assert.equal(fitPreview(700,500),.8);
  assert.equal(fitPreview(100,80),.25);
  assert.equal(fitPreview(0,0),1);
  assert.equal(changeZoom(.25,-.1),.25);
  assert.equal(changeZoom(2,.1),2);
  assert.equal(changeZoom(.8,.1),.9);
});
test("unresolved style, events and localized text cannot masquerade as runtime preview",()=>{
  assert.deepEqual(previewLimit({element:{type:"component",kind:"text"},style:"s",events:[{}],properties:{text:{key:"greeting"}}}),["Named style not applied","Events not executed","Localized or nonliteral text not resolved"]);
});

import {contractFor,defaultContract,defaultLayout,geometry,localizedLabel,parseCoordinate,parsePoints,enumPairs} from "../src/v2.ts";
test("v2 palette admits only compatible writable string and discrete enum targets",()=>{
 const project={tags:[{id:"str",name:"Text",dataType:"string",access:"readWrite"},{id:"ro",name:"Read",dataType:"string"},{id:"word",name:"Word",dataType:"uint64",access:"readWrite"},{id:"wo",name:"Write",dataType:"uint64",access:"write"}],v2:{bindings:{enumerations:[{id:"enum",name:"Exact",dataType:"uint64",entries:[{label:"Max",value:18446744073709551615n}]}]}}};
 assert.deepEqual(defaultContract("textInput",project),{kind:"textInput",tag:"str",maxLength:80});
 assert.deepEqual(defaultContract("dropDown",project),{kind:"dropDown",tag:"word",enumeration:"enum"});
 assert.equal(enumPairs(project).length,1);
 assert.equal(defaultContract("textInput",{}),undefined);
 assert.equal(defaultContract("dropDown",{}),undefined);
 assert.deepEqual(defaultLayout("line").width,{mode:"fixed",value:120});
 assert.equal(project.v2.bindings.enumerations[0].entries[0].value,18446744073709551615n);
});
test("v2 geometry and numeric edits are finite and reject malformed coordinates",()=>{
 for(const v of [""," ","NaN","Infinity","0x10","1e999","1,2"])assert.equal(parseCoordinate(v),undefined);
 assert.equal(parseCoordinate("-2.5"),-2.5);
 assert.deepEqual(parsePoints("0,0\n4,0\n-2,6"),[{x:0,y:0},{x:4,y:0},{x:-2,y:6}]);
 assert.equal(parsePoints("0,0\n1,2"),undefined);
 assert.equal(parsePoints("0,0\n1,2\n,3"),undefined);
 for(const k of ["line","arrow","polygon"]){
   const c=defaultContract(k,{}),g=geometry(c);assert.ok(g);assert.ok(g.viewBox.split(" ").map(Number).every(Number.isFinite));
   assert.equal(previewLimit({element:{type:"component",kind:k}}).length,0);
   if(k==="arrow")assert.deepEqual(g.head[0],c.end);
 }
 assert.equal(geometry({kind:"arrow",start:{x:1,y:1},end:{x:1,y:1},strokeWidth:1,strokeColor:"#000000",headLength:1}),undefined);
});
test("v2 preview resolves labels by default locale and isolates contract lookup",()=>{
 const contract=defaultContract("line",{}),p={localization:{defaultLocale:"it",strings:{hello:{it:"Ciao",en:"Hello"}}},v2:{components:{components:[{id:"n-line",contract}]}}};
 assert.equal(contractFor(p,"n-line"),contract);
 assert.equal(contractFor(p,"missing"),undefined);
 assert.equal(localizedLabel({textKey:"hello"},p),"Ciao");
 assert.equal(localizedLabel({textKey:"missing"},p),"[missing]");
 assert.equal(localizedLabel("literal",p),"literal");
 const style=nodeStyle({element:{type:"component",kind:"line"},layout:{position:{x:12,y:8}}},{type:"absolute"});
 assert.equal(style.position,"absolute");assert.equal(style.left,12);assert.equal(style.top,8);
});

test("computePreviewBounds resolves nested Column/Row/Box/Absolute, visibility, clip and resizing deterministically",()=>{
  const nested={
    id:"n-root",element:{type:"column",spacing:12},layout:{width:{mode:"fixed",value:800},height:{mode:"fixed",value:480},padding:{top:16,end:16,bottom:16,start:16}},
    children:[
      {id:"n-hdr",element:{type:"component",kind:"text"},layout:{width:{mode:"fill"},height:{mode:"fixed",value:40}}},
      {id:"n-row",element:{type:"row",spacing:10,alignment:"center"},layout:{width:{mode:"fill"},weight:1},children:[
        {id:"n-left",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fixed",value:200},height:{mode:"fill"}}},
        {id:"n-right",element:{type:"column",arrangement:"spaceBetween"},layout:{weight:1,height:{mode:"fill"}},children:[
          {id:"n-top",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fill"},height:{mode:"fixed",value:50}}},
          {id:"n-hid",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fill"},height:{mode:"fixed",value:30},visibility:"hidden"}},
          {id:"n-col",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fill"},height:{mode:"fixed",value:80},visibility:"collapsed"}},
          {id:"n-bot",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fill",fraction:0.5},height:{mode:"fixed",value:40},crossAlign:"end"}}
        ]}
      ]},
      {id:"n-ftr",element:{type:"component",kind:"text"},layout:{width:{mode:"fill"},height:{mode:"fixed",value:28}}}
    ]
  };
  const boxes=Object.fromEntries(computePreviewBounds(nested,800,480).map(b=>[b.id,b]));
  assert.equal(boxes["n-col"],undefined);
  assert.equal(boxes["n-hid"].visibility,"hidden");
  assert.equal(boxes["n-hdr"].width,768);assert.equal(boxes["n-hdr"].y,16);
  assert.equal(boxes["n-row"].height,356);
  assert.equal(boxes["n-right"].width,558);
  assert.equal(boxes["n-bot"].width,279);
  assert.equal(boxes["n-bot"].x,boxes["n-right"].x+279);
  assert.equal(boxes["n-ftr"].y,436);

  const boxAbs={
    id:"n-box",element:{type:"box",contentAlignment:"center"},layout:{width:{mode:"fixed",value:600},height:{mode:"fixed",value:400},padding:{top:20,end:20,bottom:20,start:20},clip:true},
    children:[
      {id:"n-abs",element:{type:"absolute"},layout:{width:{mode:"fixed",value:300},height:{mode:"fixed",value:200},clip:true},children:[
        {id:"n-a",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fixed",value:90},height:{mode:"fixed",value:50},position:{x:15,y:25}}},
        {id:"n-ov",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fixed",value:120},height:{mode:"fixed",value:60},position:{x:240,y:170}}}
      ]}
    ]
  };
  const ab=Object.fromEntries(computePreviewBounds(boxAbs,600,400).map(b=>[b.id,b]));
  assert.equal(ab["n-abs"].x,150);assert.equal(ab["n-abs"].y,100);
  assert.equal(ab["n-a"].x,165);assert.equal(ab["n-a"].y,125);
  assert.equal(ab["n-ov"].clippedWidth,60);assert.equal(ab["n-ov"].clippedHeight,30);

  assert.throws(()=>computePreviewBounds({id:"bad",element:{type:"unknown"}},800,480),/Unsupported element type/);
  assert.throws(()=>computePreviewBounds({id:"bad",element:{type:"instance",definition:"missing"}},800,480),/Unknown component definition/);
  assert.throws(()=>computePreviewBounds(nested,0,480),/Viewport dimensions/);
});

test("computePreviewBounds resolves Grid, Scroll, Instance and wrapped Row/Column (Phase 3D)",()=>{
  const defs=[{
    id:"def-card",
    root:{
      id:"n-def-root",element:{type:"column",spacing:4},layout:{width:{mode:"fill"},height:{mode:"fill"}},
      children:[{id:"n-def-lbl",element:{type:"component",kind:"text"},layout:{width:{mode:"fill"},height:{mode:"fixed",value:24}}}]
    }
  }];
  const full={
    id:"n-root",element:{type:"column",spacing:12},layout:{width:{mode:"fixed",value:800},height:{mode:"fixed",value:480},padding:{top:16,end:16,bottom:16,start:16}},
    children:[
      {
        id:"n-grid",element:{type:"grid",columns:[{mode:"fixed",value:160},{mode:"fraction",weight:1}],rows:[{mode:"fixed",value:60},{mode:"fraction",weight:1}],columnGap:10,rowGap:8},
        layout:{width:{mode:"fill"},height:{mode:"fixed",value:160}},
        children:[
          {id:"n-ga",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fill"},height:{mode:"fill"},gridCell:{column:0,row:0}}},
          {id:"n-gb",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fill"},height:{mode:"fill"},gridCell:{column:1,row:0}}},
          {id:"n-gc",element:{type:"instance",definition:"def-card"},layout:{width:{mode:"fill"},height:{mode:"fill"},gridCell:{column:0,row:1,columnSpan:2}}}
        ]
      },
      {
        id:"n-wrap",element:{type:"row",spacing:8,wrap:true},layout:{width:{mode:"fixed",value:360},height:{mode:"fixed",value:80}},
        children:[
          {id:"n-w0",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fixed",value:160},height:{mode:"fixed",value:32}}},
          {id:"n-w1",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fixed",value:160},height:{mode:"fixed",value:32}}},
          {id:"n-w2",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fixed",value:160},height:{mode:"fixed",value:32}}}
        ]
      },
      {
        id:"n-scroll",element:{type:"scroll",direction:"vertical"},layout:{width:{mode:"fixed",value:360},height:{mode:"fixed",value:100},clip:true},
        children:[
          {id:"n-sc",element:{type:"component",kind:"rectangle"},layout:{width:{mode:"fill"},height:{mode:"fixed",value:200}}}
        ]
      }
    ]
  };
  const boxes=Object.fromEntries(computePreviewBounds(full,800,480,defs).map(b=>[b.id,b]));
  assert.equal(boxes["n-ga"].width,160);assert.equal(boxes["n-ga"].height,60);
  assert.equal(boxes["n-gb"].x,16+160+10);assert.equal(boxes["n-gb"].width,768-160-10);
  assert.equal(boxes["n-gc"].y,16+60+8);assert.equal(boxes["n-gc"].width,768);assert.equal(boxes["n-gc"].height,92);
  assert.equal(boxes["n-gc/n-def-root"].width,768);assert.equal(boxes["n-gc/n-def-lbl"].height,24);
  assert.equal(boxes["n-w0"].x,16);assert.equal(boxes["n-w1"].x,16+168);
  assert.equal(boxes["n-w2"].x,16);assert.equal(boxes["n-w2"].y,boxes["n-wrap"].y+40);
  assert.equal(boxes["n-sc"].height,200);assert.equal(boxes["n-sc"].clippedHeight,100);
});

test("an auto grid track consumes its explicit child size, not a fraction",()=>{
  const fixed=value=>({mode:"fixed",value});
  const grid={id:"grid",element:{type:"grid",columns:[{mode:"auto"},{mode:"fraction",weight:1}],rows:[fixed(30)],columnGap:6},
    children:[{id:"a",element:{type:"component"},layout:{width:fixed(24),height:fixed(10),gridCell:{column:0,row:0}}},
      {id:"b",element:{type:"component"},layout:{width:{mode:"fill"},height:fixed(10),gridCell:{column:1,row:0}}}]};
  const b=computePreviewBounds(grid,120,30).find(n=>n.id==="b");
  assert.equal(b.x,30);
  assert.equal(b.width,90);
  assert.equal(nodeStyle(grid).gridTemplateColumns,"max-content minmax(0, 1fr)");
});

test("wrapped rows arrange each line and honor a child's cross alignment",()=>{
  const fixed=value=>({mode:"fixed",value});
  const node=(id,w,h,crossAlign)=>({id,element:{type:"component"},layout:{width:fixed(w),height:fixed(h),crossAlign}});
  const root={id:"wrap",element:{type:"row",wrap:true,arrangement:"center",alignment:"end",spacing:5},
    children:[node("a",30,10),node("b",30,20),node("c",60,10,"start")]};
  const b=Object.fromEntries(computePreviewBounds(root,90,60).map(x=>[x.id,x]));
  assert.deepEqual([b.a.x,b.a.y,b.b.x,b.b.y,b.c.x,b.c.y],[12.5,10,47.5,0,15,25]);
});
