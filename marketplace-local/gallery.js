const $ = id => document.getElementById(id);
const names = {SAMPLE_APP:"Application", TEMPLATE:"Page ou composant", LIBRARY:"Bibliothèque"};
const facets = [["Pub Package","PUB_PACKAGE"],["Animation","ANIMATION"],["Firestore","FIRESTORE"],["Auth","AUTH"],["API","API"],["Gratuit","FREE"]];
const categories = ["Business","E-Commerce","AI & Chat","Dashboard & CRM","Food & Delivery","Health & Fitness","Social","Calendar","Education"];
const number = n => Number(n).toLocaleString("fr-FR");
const label = s => s.replaceAll("_"," ").toLowerCase();
const price = h => h.price===0 || h.confirmedFree ? "Gratuit" : h.price==null ? "Prix non renseigné" : (h.price/100).toLocaleString("fr-FR",{style:"currency",currency:"USD"});
function el(tag,text,cls) {const e=document.createElement(tag);if(text!=null)e.textContent=text;if(cls)e.className=cls;return e;}
function button(title,click,pressed) {const b=el("button",title);b.onclick=click;if(pressed!==undefined)b.setAttribute("aria-pressed",String(pressed));return b;}
function link(title,url,cls) {const a=el("a",title,cls);a.href=url;return a;}
function image(path,title) {const i=el("img");i.src=path;i.alt=title;i.loading="lazy";return i;}
function inSection(h,s) {
  switch(s){case "":case "all":return true;case "starters":return h.starter;case "featured":return h.featured;case "premium":return h.kind==="SAMPLE_APP"&&!h.source;case "free":return h.source;default:return h.category===s;}
}
function hasFacet(h,key) {return !key || (key==="FREE"?h.source:h.features.includes(key)||h.services.includes(key));}
function catalog(){
  const params=new URLSearchParams(location.hash.slice(1));
  const set=(key,val)=>{if(val)params.set(key,val);else params.delete(key);if(key!=="page")params.delete("page");history.replaceState(null,"",location.pathname.split("/").pop()+location.search+(params.size?"#"+params:""));draw();};
  const get=k=>params.get(k)||"";
  const sectionButton=(title,key,badge)=>{const b=button(title,()=>set("section",key),get("section")===key);if(badge)b.append(el("small",badge));return b;};
  function cards(items){
    const grid=el("div",null,"cards");
    for(const h of items){
      const a=link("","template.html?id="+encodeURIComponent(h.id)+(params.size?"#"+params:""),"card");
      if(h.images[0])a.append(image(h.images[0],""));
      const stats=[];
      if(h.objects.PAGE)stats.push(number(h.objects.PAGE)+" pages");if(h.objects.COMPONENT)stats.push(number(h.objects.COMPONENT)+" composants");
      if(h.services.some(s=>s==="FIRESTORE"||s.startsWith("FIREBASE_")))stats.push("Firebase");
      a.append(el("span",price(h),"price"),el("strong",h.name),el("small",stats.join(" · ")||[names[h.kind],h.category].filter(Boolean).join(" · ")));grid.append(a);
    }
    return grid;
  }
  function draw(){
    $("q").value=get("q");
    $("collections").replaceChildren(sectionButton("Pour vous","","Sélection"),sectionButton("À la une","featured"));
    $("categories").replaceChildren(...categories.map(cat=>sectionButton(cat,cat,number(marketItems.filter(h=>h.kind==="SAMPLE_APP"&&h.category===cat).length))));
    $("all").replaceChildren(sectionButton("Toute la marketplace","all","›"));
    $("platforms").replaceChildren(...["Mobile","Web"].map(v=>button(v,()=>set("platform",get("platform")===v?"":v),get("platform")===v)));
    const q=get("q").trim().toLocaleLowerCase();
    const base=marketItems.filter(h=>inSection(h,get("section"))&&(!get("kind")||h.kind===get("kind"))&&(!q||[h.name,h.category,...h.tags].join(" ").toLocaleLowerCase().includes(q))&&(!get("platform")||h.platforms.some(v=>get("platform")==="Web"?v==="WEB":v==="ANDROID"||v==="IOS")));
    $("facets").replaceChildren(...facets.map(([name,key])=>button(name+"  "+number(base.filter(h=>hasFacet(h,key)).length),()=>set("feature",get("feature")===key?"":key),get("feature")===key)));
    const results=$("results");results.replaceChildren();
    if(!params.size){
      for(const [key,title,n,caption] of [["starters","Applications de départ",5,"Modèles gratuits"],["premium","Modèles premium",6,"De la communauté"],["free","Modèles gratuits",6,"De la communauté"],["featured","À la une",8,""]]){
        const items=base.filter(h=>inSection(h,key));
        if(key==="starters"){
          const order=["Meal Planner","Treads.io","FinWallet","FlutterMet","UpHomes"];
          items.sort((a,b)=>order.findIndex(n=>a.name.startsWith(n))-order.findIndex(n=>b.name.startsWith(n)));
        }
        const head=el("div",null,"section-title");
        head.append(el("h2",title),el("small",[number(items.length),caption].filter(Boolean).join(" · ")),button("Tout voir",()=>set("section",key)));results.append(head,cards(items.slice(0,n)));
      }
    }else{
      const hits=base.filter(h=>hasFacet(h,get("feature"))),pages=Math.ceil(hits.length/18);
      const page=Math.max(0,Math.min(Number.parseInt(get("page"),10)||0,pages-1));
      const nav=el("div",null,"pager"),prev=button("‹",()=>set("page",String(page-1))),next=button("›",()=>set("page",String(page+1)));
      prev.disabled=!page;next.disabled=page+1>=pages;prev.ariaLabel="Page précédente";next.ariaLabel="Page suivante";
      const types=el("select");types.ariaLabel="Type de modèle";
      for(const [v,t] of [["","Tous les types"],...Object.entries(names)])types.append(new Option(t,v));types.value=get("kind");types.onchange=()=>set("kind",types.value);
      nav.append(el("strong",number(hits.length)+(hits.length===1?" résultat":" résultats")),types,prev,el("span",pages?(page+1)+" / "+pages:"0 / 0"),next,link("Réinitialiser","index.html","action"));
      results.append(nav,cards(hits.slice(page*18,(page+1)*18)));
    }
  }
  $("q").oninput=()=>set("q",$("q").value);draw();
}
function external(title,url){
  let u;try{u=new URL(url);}catch{return null;}if(u.protocol!=="https:")return null;
  const a=link(title,u.href,"action");a.target="_blank";a.rel="noopener";return a;
}
function facts(parent,heading,entries){
  if(!entries.length)return;
  const dl=el("dl",null,"facts");for(const [k,v] of entries)dl.append(el("dt",k),el("dd",v));parent.append(el("h2",heading),dl);
}
function prose(text){
  const section=el("div",null,"prose");let list=null;
  for(const raw of String(text||"").split(/\r?\n/)){
    const line=raw.trim();if(!line){list=null;continue;}
    const heading=/^#{1,6}\s+(.*)/.exec(line), bullet=/^([-*]|\d+\.)\s+(.*)/.exec(line);
    let block;
    if(bullet){
      const tag=/^\d/.test(bullet[1])?"ol":"ul";
      if(!list||list.localName!==tag){list=el(tag);if(tag==="ol")list.start=parseInt(bullet[1],10);section.append(list);}
      block=el("li");list.append(block);
    }else{list=null;block=el(heading?"h3":"p");section.append(block);}
    const content=heading?heading[1]:bullet?bullet[2]:line;
    for(const part of content.split(/(\*\*.+?\*\*|`[^`]+`)/g)){
      if(part.startsWith("**")&&part.endsWith("**"))block.append(el("strong",part.slice(2,-2)));
      else if(part.startsWith("`")&&part.endsWith("`"))block.append(el("code",part.slice(1,-1)));
      else block.append(document.createTextNode(part));
    }
  }
  return section;
}
function detail(){
  $("back").href="index.html"+location.hash;
  const id=new URLSearchParams(location.search).get("id"), h=marketItems.find(x=>x.id===id);
  if(!h){$("item").append(el("h1","Modèle introuvable"),link("Parcourir les modèles","index.html","action"));return;}
  document.title=h.name+" · FullApp";
  const grid=el("div",null,"detail-grid"),photos=el("section",null,"gallery"),info=el("article",null,"info");
  photos.ariaLabel="Captures du modèle";
  for(const [i,path] of h.images.entries()){const a=link("",path);a.append(image(path,h.name+" — vue "+(i+1)));photos.append(a);}
  if(h.images.length){const hero=image(h.images[0],h.name);hero.className="mobile-hero";grid.append(hero);}
  grid.append(photos,info);$("item").append(grid);
  info.append(el("span",names[h.kind],"kind"),el("h1",h.name));
  const meta=el("div",null,"meta");meta.append(el("strong",price(h),"detail-price"));
  const ratings=h.ratings||{};
  if(ratings.total_count)meta.append(el("span","★ "+number(ratings.avg_rating)+" / 5 · "+number(ratings.total_count)+" avis","muted"));
  info.append(meta,prose(h.description));
  const actions=el("div",null,"actions");
  if(h.source){
    for(const [title,path,cls] of [["Archive pour FullApp","fullapp/"+id+".zip","action primary"],["Modèle original","templates/"+id+".pbtxt","action"],["Source JSON","decoded/"+id+".json","action"]]){
      const a=link(title,path,cls);a.download="";actions.append(a);
    }
  }
  const demo=external("Tester en ligne ↗",h.demo);if(demo)actions.append(demo);
  actions.append(external("Fiche d’origine ↗","https://marketplace.flutterflow.io/item/"+id));info.append(actions);
  const tabs=el("nav",null,"tabs"),content=el("section");tabs.ariaLabel="Rubriques de la fiche";info.append(tabs,content);
  function show(tab){
    tabs.replaceChildren(...["Détails","Instructions","Avis"].map(t=>button(t,()=>show(t),t===tab)));content.replaceChildren();
    if(tab==="Instructions"){content.append(el("h2",tab),prose(h.usage||"Aucune instruction fournie."));const doc=external("Documentation ↗",h.documentation);if(doc)content.append(doc);return;}
    if(tab==="Avis"){if(!ratings.total_count){content.append(el("p","Aucune note enregistrée."));return;}
      facts(content,"Notes publiées",["five","four","three","two","one"].map((v,i)=>[(5-i)+" ★",number(ratings[v+"_count"]||0)]));content.append(external("Lire les avis en ligne ↗","https://marketplace.flutterflow.io/item/"+id));return;}
    facts(content,"Contenu du modèle",Object.entries(h.objects).map(([k,v])=>[label(k),number(v)]));
    for(const [heading,values] of [["Intégrations",h.services],["Fonctionnalités",h.features]])if(values.length)content.append(el("h2",heading),...values.map(v=>el("span",label(v),"tag")));
    facts(content,"Fiche technique",[["Téléchargements",number(h.downloads)],["Plateformes",h.platforms.join(" · ")],["Catégorie",h.category],["Mise à jour",h.updated],["Version",h.version]].filter(([,v])=>v!=null&&v!==""));
    if(h.tags.length)content.append(el("h2","Tags"),...h.tags.map(v=>el("span",v,"tag")));
  }
  show("Détails");
}
if($("item"))detail();else catalog();
