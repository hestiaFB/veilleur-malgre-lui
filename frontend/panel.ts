import {LitElement,html,nothing,css,type TemplateResult} from 'lit';
import {customElement,property,state} from 'lit/decorators.js';
import {hubStyles,modernStyles,pageStyles,pageHead,listSection,listRow,moreRow,noteBox,hassChanged} from './socle/ui';
import {t,addDictionary,setLanguage} from './socle/i18n';
import {version as VERSION} from './package.json';

/* The keeper's page in the Hestia-FB panel, one page under Hestia Weather's menu (socle 1.29, a complement and not a brick):
   the story in large with what is playing and the weather it follows, every scene to launch in the order of the scripts, and the one setting it has, only when there is a
   choice of weather, saved as soon as it is chosen. The story itself is the card. */
addDictionary('en',()=>import('./words').then(m=>m.EN));
addDictionary('de',()=>import('./words').then(m=>m.DE));

const REPO='https://github.com/hestiaFB/veilleur-malgre-lui';
const CARD=`/hestia_keeper-assets/hestia-keeper-card.js?v=${VERSION}`;
type Hass={callWS:<T>(msg:Record<string,unknown>)=>Promise<T>;connection:{subscribeMessage:<T>(callback:(m:T)=>void,msg:Record<string,unknown>)=>Promise<()=>Promise<void>>};language?:string;themes?:{darkMode?:boolean}};
type View={air:Record<string,number>;source:{kind:'hestia'|'entity';name:string;condition:string|null}|null};
type Settings={place:string|null;weather_entity:string|null;places:{entry_id:string;title:string}[];entities:{entity_id:string;name:string}[]};
type Scene={name:string;title:string;shelf:number;number:number;events:(string|null)[]};
type Playing={state:number;name:string;title:string;shelf:number;number:number;event:number;step:number;steps:number;doing:string;taps:number;tapped:string};
type Card=HTMLElement&{hass?:Hass;scenes:Scene[];playing?:Playing;telling:boolean;held:boolean;step:(way:-1|1,scene?:boolean)=>void;setConfig:(c:Record<string,unknown>)=>void;play:(scene?:string,event?:number)=>void};

/** The shelves of the scripts, by the number the game gives (Rayon in jeu/src/scenes.rs). */
const shelves=():string[]=>[t('Son travail'),t('Sa vie quotidienne'),t('Ses loisirs'),t('La mouette et lui'),t('Les petits événements'),t('L’établi et la radio'),t('Les grandes histoires'),t('La vraie météo'),t('Les fêtes'),
 t('Les saisons'),t('Les scènes rares'),t('Pannes : les animaux'),t('Pannes : la mer, le ciel et les visiteurs'),t('Les réparations'),t('Les catastrophes de fin'),t('Les fins heureuses'),t('Quand on touche l’écran')];
/** The weather an event needs (Ciel in jeu/src/scenes.rs). */
const needs=():Record<string,string>=>({Orage:t('orage'),Vent:t('vent'),Neige:t('neige'),NeigeAuSol:t('neige au sol'),Brume:t('brouillard'),PluieEtVent:t('pluie et vent'),Chaud:t('grosse chaleur'),Pluie:t('pluie'),Grele:t('grêle'),
 Beau:t('ciel dégagé'),Couvert:t('ciel couvert'),Eclaircie:t('éclaircies'),Gel:t('gel')});
/** What a tap on the picture landed on. */
const targets=():Record<string,string>=>({moquerie:t('la mouette'),coucou:t('le gardien'),l_ampoule:t('le phare'),la_baleine:t('la mer'),feu:t('le feu'),pin:t('le pin'),tente:t('la tente'),maison:t('la maison'),astre:t('le soleil ou la lune'),
 ciel:t('le ciel'),rien:t('rien de spécial')});
/** The buttons of the player (Material icons: skip_previous, chevron_left, pause, play_arrow, chevron_right, skip_next). */
const ICONS={before:'M15.41 7.41 14 6l-6 6 6 6 1.41-1.41L10.83 12z',after:'M10 6 8.59 7.41 13.17 12l-4.58 4.59L10 18l6-6z',back:'M6 6h2v12H6zm3.5 6 8.5 6V6z',hold:'M6 19h4V5H6v14zm8-14v14h4V5h-4z',go:'M8 5v14l11-7z',next:'m6 18 8.5-6L6 6v12zM16 6v12h2V6h-2z'};
/** « Œuf » is found with « oeuf », « météo » with « meteo ». */
const plain=(text:string)=>text.toLowerCase().replace(/œ/g,'oe').normalize('NFD').replace(/[\u0300-\u036f]/g,'').replace(/[’']/g,' ');

/** Home Assistant's conditions, said simply. */
const sky=():Record<string,string>=>({'clear-night':t('ciel dégagé'),sunny:t('soleil'),partlycloudy:t('éclaircies'),cloudy:t('ciel couvert'),exceptional:t('temps exceptionnel'),fog:t('brouillard'),
 rainy:t('pluie'),pouring:t('forte pluie'),lightning:t('orage'),'lightning-rainy':t('orage et pluie'),hail:t('grêle'),snowy:t('neige'),'snowy-rainy':t('pluie et neige'),windy:t('vent'),'windy-variant':t('vent et nuages')});

@customElement('hestia-keeper-setup')
export class KeeperSetup extends LitElement{
 static styles=[hubStyles,modernStyles,pageStyles,css`
  .story{margin:0 0 12px;border-radius:16px;overflow:hidden}
  .now{display:flex;flex-wrap:wrap;gap:8px 16px;align-items:center;margin:0 0 22px;padding:14px 16px;border:1px solid var(--nk-border);border-radius:16px;background:var(--nk-surface)}
  .now .title{flex:1 1 150px;min-width:0}.now .title small{display:block}.now h2{margin:2px 0 0;font-size:var(--nw-fs-title,17px);line-height:1.35}
  .now small,.now .step{color:var(--nk-muted);font-size:var(--nw-fs-small,12px);line-height:1.5}
  .now .step{flex:1 0 100%;min-width:0;max-width:100%;font-variant-numeric:tabular-nums;min-height:1.5em}.now .step span{display:block;overflow:hidden;white-space:nowrap;text-overflow:ellipsis}.now code{font-size:inherit}.now .number{min-width:0;margin-right:.55em}
  /* First and at the top: the buttons never move under the finger from one scene to the next. */
  .player{display:flex;flex:none;align-self:flex-start;gap:4px}
  .player button{display:grid;place-content:center;width:44px;min-height:44px;height:44px;margin:0;padding:0;border:1px solid var(--nk-border);border-radius:50%;background:none;color:inherit;cursor:pointer}
  .player button[aria-pressed=true]{border-color:var(--primary-text-color);background:var(--nk-selected,var(--nk-surface))}
  .player svg{width:22px;height:22px;fill:currentColor}
  .number{display:inline-block;min-width:2.3em;color:var(--nk-muted);font-weight:500;font-variant-numeric:tabular-nums}
  .find{display:block;margin:0;padding:12px 16px}.find input{box-sizing:border-box;width:100%;min-height:44px;margin:0}
  .scenes{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,330px),1fr));gap:4px;margin:0;padding:8px 12px 14px;list-style:none}
  .scenes li{display:grid;margin:0;max-width:none}
  .scenes button{display:flex;align-items:baseline;gap:4px;min-height:44px;margin:0;padding:11px 12px;border:0;border-radius:12px;background:none;color:inherit;font:inherit;font-size:var(--nw-fs-text,14px);line-height:1.4;text-align:left;cursor:pointer}
  .scenes button>span:nth-child(2){flex:1;min-width:0}
  @media(hover:hover) and (pointer:fine){.scenes button:hover{background:color-mix(in srgb,var(--nk-selected,var(--nk-surface)) 70%,transparent)}}
  .scenes button[aria-current]{background:var(--nk-selected,var(--nk-surface));font-weight:600}
  .scenes button[aria-current]:after{content:'';align-self:center;flex:none;width:8px;height:8px;border-radius:50%;background:var(--primary-color)}
  .events{flex:none;color:var(--nk-muted);font-size:var(--nw-fs-small,12px);font-weight:400}
  .none{margin:0;padding:14px 16px;color:var(--nk-muted)}
  @media(max-width:640px){.versions,.now .title{flex-basis:100%}.scenes{padding:4px 6px 10px}.nk-more-body .scenes{gap:0}}
  select{min-height:44px;max-width:min(320px,55vw)}`];
 @property({attribute:false}) hass?:Hass;
 @property({attribute:false}) route?:{prefix?:string;path:string};
 @state() private view?:View;
 @state() private settings?:Settings;
 @state() private scenes:Scene[]=[];
 @state() private playing?:Playing;
 @state() private looked='';
 @state() private failed?:string;
 /** When the last tap on the picture was received. */
 private tapped?:Date;
 private card?:Card;
 private stop?:Promise<()=>Promise<void>>;

 connectedCallback(){super.connectedCallback();window.addEventListener('hestia-words',this.words);this.start();}
 disconnectedCallback(){super.disconnectedCallback();window.removeEventListener('hestia-words',this.words);void this.stop?.then(s=>s()).catch(()=>{});this.stop=undefined;}
 private words=()=>this.requestUpdate();
 // `hass` changes with every state of the home: the card needs it, the page does not.
 shouldUpdate(changed:Map<string,unknown>){if(this.card&&changed.has('hass'))this.card.hass=this.hass;this.start();
  return changed.size!==1||!changed.has('hass')||hassChanged(changed.get('hass') as Hass|undefined,this.hass);}
 willUpdate(){setLanguage(this.hass?.language);this.setAttribute('data-theme',this.hass?.themes?.darkMode!==false?'dark':'light');}

 private start(){
  if(!this.hass||this.stop||!this.isConnected)return;
  this.stop=this.hass.connection.subscribeMessage<View>(v=>{
   // Hestia Weather came or went: the page's choices are not the same.
   if(this.view&&this.view.source?.kind!==v.source?.kind)void this.load();
   this.view=v;
  },{type:'hestia_keeper/subscribe'});
  this.stop.catch(e=>this.refuse(e));
  void this.load();
  void this.open();
 }
 private refuse(e:unknown){this.failed=(e as {message?:string}).message??String(e);}
 private async load(){try{this.settings=await this.hass!.callWS<Settings>({type:'hestia_keeper/settings'});}catch(e){this.refuse(e);}}
 /** The story: its own card, loaded when no dashboard has done it yet. */
 private async open(){
  if(this.card)return;
  try{
   if(!customElements.get('hestia-keeper-card'))await import(/* @vite-ignore */ CARD);
   await customElements.whenDefined('hestia-keeper-card');
   const card=document.createElement('hestia-keeper-card') as Card;
   card.setConfig({shape:'screen',quality:'smooth'});card.hass=this.hass;
   card.addEventListener('keeper-scenes',()=>{this.scenes=card.scenes;});
   card.addEventListener('keeper-playing',()=>{
    if(card.playing&&card.playing.taps!==this.playing?.taps)this.tapped=card.playing.taps?new Date():undefined;
    this.playing=card.playing;
   });
   card.telling=true;
   this.card=card;this.requestUpdate();
  }catch(e){this.refuse(e);}
 }
 private async choose(change:Partial<Settings>){
  this.failed=undefined;
  try{await this.hass!.callWS({type:'hestia_keeper/set_settings',...change});}catch(e){this.refuse(e);}
  await this.load();
 }
 private play(scene?:string,event?:number){this.card?.play(scene,event);this.requestUpdate();this.card?.scrollIntoView({behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth',block:'center'});}

 render(){
  return html`<main>${this.failed?noteBox(t('Cela n’a pas marché'),this.failed):nothing}
   ${this.story()}</main>`;
 }

 private story():TemplateResult{
  const source=this.view?.source;
  return html`${pageHead({title:t('Veilleur malgré lui'),subtitle:t('Il n’a qu’une chose à faire : garder le phare allumé.'),
    actions:[{label:t('Scénette suivante'),onClick:()=>this.play(),disabled:!this.scenes.length}]})}
   <div class="story">${this.card??nothing}</div>${this.now()}
   ${this.view?listSection(t('Le temps sur l’île'),[source?listRow({label:source.name,sub:source.kind==='hestia'?t('Lu dans Hestia Weather'):t('Lu dans une entité météo de Home Assistant'),value:source.condition?sky()[source.condition]:t('pas encore connu')})
     :listRow({label:t('Aucune météo trouvée'),sub:t('Le ciel de l’île reste calme. Installez Hestia Weather, ou une intégration météo.'),level:'todo'}),this.choice()]):nothing}
   ${this.library()}${this.about()}`;
 }

 private hold(){if(this.card){this.card.held=!this.card.held;this.requestUpdate();}}
 private player(){
  const held=!!this.card?.held,button=(icon:keyof typeof ICONS,label:string,go:()=>void,pressed?:boolean)=>html`<button type="button" title=${label} aria-label=${label} aria-pressed=${pressed===undefined?nothing:String(pressed)} @click=${go}><svg viewBox="0 0 24 24" aria-hidden="true"><path d=${ICONS[icon]}></path></svg></button>`;
  return html`<div class="player" role="group" aria-label=${t('Étape par étape')}>${button('back',t('Scène précédente'),()=>this.card?.step(-1,true))}${button('before',t('Étape précédente'),()=>this.card?.step(-1))}${button(held?'go':'hold',held?t('Reprendre'):t('Mettre en pause'),()=>this.hold(),held)}${button('after',t('Étape suivante'),()=>this.card?.step(1))}${button('next',t('Scène suivante'),()=>this.card?.step(1,true))}</div>`;
 }

 /** What is playing, under the picture: the scene, which of its events, the step it is at, and the last tap received. A click plays it again. */
 private now(){
  const p=this.playing;if(!p)return nothing;
  const scene=p.state===1?this.scenes.find(s=>s.name===p.name):undefined,weather=needs();
  const version=(n:number,label:string)=>html`<button type="button" class="nk-chip" aria-pressed=${String(p.event===n)} title=${t('Rejouer cette version')} @click=${()=>this.play(p.name,n)}>${label}</button>`;
  const event=(n:number)=>{const w=scene?.events[n-1];return t('Événement {n}',{n})+(w?` · ${weather[w]??w}`:'');};
  const steps=[p.state===1&&p.steps?html`<span title=${p.doing}>${t('Étape {n} sur {total}',{n:p.step,total:p.steps})} : <code>${p.doing}</code></span>`:nothing,
   p.taps&&this.tapped?html`<span>${t('Dernier appui sur l’image : {where}, à {time}',{where:targets()[p.tapped]??p.tapped,time:this.tapped.toLocaleTimeString(this.hass?.language)})}</span>`:nothing];
  return html`<section class="now" aria-label=${t('En ce moment')}>${this.player()}<div class="title"><small>${this.card?.held?t('En pause'):t('En ce moment')}${p.state===1?` · ${shelves()[p.shelf]}`:nothing}</small>
    <h2>${p.state===1?html`${p.number?html`<span class="number">${p.number}</span>`:nothing}${t(p.title)}`:p.state===2?t('Le rideau tombe, une autre histoire arrive'):t('Rien, pendant quelques secondes')}</h2></div>
   ${scene?html`<div class="nk-chips versions">${scene.events.length?[version(0,t('Sans événement')),...scene.events.map((_,i)=>version(i+1,event(i+1)))]
     :html`<button type="button" class="nk-chip" @click=${()=>this.play(p.name)}>${t('Rejouer')}</button>`}</div>`:nothing}
   <div class="step">${steps}</div></section>`;
 }

 /** Every scene, on the shelves of the scripts, with its number there. */
 private library(){
  if(!this.scenes.length)return nothing;
  const words=plain(this.looked).split(/\s+/).filter(Boolean),found=this.scenes.filter(s=>{const text=`${s.number} ${plain(t(s.title))}`;return words.every(w=>text.includes(w));});
  const list=(scenes:Scene[])=>html`<ul class="scenes">${scenes.map(s=>html`<li><button type="button" aria-current=${this.playing?.state===1&&this.playing.name===s.name?'true':nothing} @click=${()=>this.play(s.name)}>
    <span class="number">${s.number||'·'}</span><span>${t(s.title)}</span>${s.events.length?html`<span class="events">${s.events.length>1?t('{n} événements',{n:s.events.length}):t('1 événement')}</span>`:nothing}</button></li>`)}</ul>`;
  return listSection(t('Les scènes'),html`<label class="find"><input type="search" .value=${this.looked} placeholder=${t('Chercher un titre ou un numéro')} aria-label=${t('Chercher un titre ou un numéro')} @input=${(e:Event)=>{this.looked=(e.target as HTMLInputElement).value;}}></label>
   ${words.length?found.length?list(found):html`<p class="none">${t('Aucune scène de ce nom.')}</p>`
    :shelves().map((title,n)=>{const on=this.scenes.filter(s=>s.shelf===n);return on.length?moreRow(title,on.length>1?t('{n} scènes',{n:on.length}):t('1 scène'),list(on)):nothing;})}`);
 }

 /** Which weather, only when there is a choice: a card may still follow another place, in its own settings. */
 private choice(){
  const s=this.settings;if(!s)return nothing;
  const pick=(label:string,sub:string|undefined,value:string|null,options:[string,string][],set:(v:string|null)=>void)=>options.length<2?nothing:listRow({label,sub,
   value:html`<select aria-label=${label} @change=${(e:Event)=>set((e.target as HTMLSelectElement).value||null)}>
   ${[['',t('Automatique')],...options].map(([v,l])=>html`<option value=${v} ?selected=${v===(value??'')}>${l}</option>`)}</select>`});
  return s.places.length?pick(t('Lieu de Hestia Weather'),t('Une carte peut suivre un autre lieu, dans ses propres réglages.'),s.place,s.places.map(p=>[p.entry_id,p.title] as [string,string]),place=>void this.choose({place}))
   :pick(t('Entité météo'),undefined,s.weather_entity,s.entities.map(e=>[e.entity_id,e.name] as [string,string]),weather_entity=>void this.choose({weather_entity}));
 }

 private about():TemplateResult{
  const link=(href:string)=>html`<a href=${href} target="_blank" rel="noreferrer">GitHub</a>`;
  return listSection(t('À propos'),[listRow({label:t('Un complément visuel de Hestia Weather'),sub:t('Tableau de bord → Ajouter une carte → Veilleur malgré lui')}),
   listRow({label:t('Version'),value:VERSION}),listRow({label:t('Page du projet'),value:link(REPO)}),listRow({label:t('Signaler un problème'),value:link(REPO+'/issues')})]);
 }
}
