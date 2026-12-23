import {LitElement,html,nothing,css,type TemplateResult} from 'lit';
import {customElement,property,state} from 'lit/decorators.js';
import {hubStyles,modernStyles,pageStyles,pageHead,listSection,listRow,noteBox,aboutPage,hassChanged,SOCLE} from './socle/ui';
import {t,addDictionary,setLanguage} from './socle/i18n';
import {version as VERSION} from './package.json';

/* The « Veilleur » tab of the Hestia-FB panel: the story in large with the weather it follows, every scene to launch, and the
   one setting it has (where the weather comes from), saved as soon as it is chosen. The story itself is the brick's card. */
addDictionary('en',()=>import('./words').then(m=>m.EN));
addDictionary('de',()=>import('./words').then(m=>m.DE));

const REPO='https://github.com/hestiaFB/veilleur-malgre-lui';
const CARD=`/hestia_keeper-assets/hestia-keeper-card.js?v=${VERSION}`;
type Hass={callWS:<T>(msg:Record<string,unknown>)=>Promise<T>;connection:{subscribeMessage:<T>(callback:(m:T)=>void,msg:Record<string,unknown>)=>Promise<()=>Promise<void>>};language?:string;themes?:{darkMode?:boolean}};
type View={air:Record<string,number>;source:{kind:'hestia'|'entity';name:string;condition:string|null}|null};
type Settings={place:string|null;weather_entity:string|null;places:{entry_id:string;title:string}[];entities:{entity_id:string;name:string}[]};
type Scene={name:string;title:string;shelf:number};
type Card=HTMLElement&{hass?:Hass;scenes:Scene[];setConfig:(c:Record<string,unknown>)=>void;play:(scene?:string)=>void};

/** Home Assistant's conditions, said simply. */
const sky=():Record<string,string>=>({'clear-night':t('ciel dégagé'),sunny:t('soleil'),partlycloudy:t('éclaircies'),cloudy:t('ciel couvert'),exceptional:t('temps exceptionnel'),fog:t('brouillard'),
 rainy:t('pluie'),pouring:t('forte pluie'),lightning:t('orage'),'lightning-rainy':t('orage et pluie'),hail:t('grêle'),snowy:t('neige'),'snowy-rainy':t('pluie et neige'),windy:t('vent'),'windy-variant':t('vent et nuages')});

@customElement('hestia-keeper-setup')
export class KeeperSetup extends LitElement{
 static styles=[hubStyles,modernStyles,pageStyles,css`
  .story{margin:0 0 22px;border-radius:16px;overflow:hidden}
  .scenes{display:flex;flex-wrap:wrap;gap:8px;padding:14px 16px}
  .scenes button{min-height:44px;padding:0 16px;border-radius:999px}
  select{min-height:44px;max-width:min(320px,55vw)}`];
 @property({attribute:false}) hass?:Hass;
 @property({attribute:false}) route?:{prefix?:string;path:string};
 @state() private view?:View;
 @state() private settings?:Settings;
 @state() private scenes:Scene[]=[];
 @state() private failed?:string;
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
 /** The story: the brick's own card, loaded when no dashboard has done it yet. */
 private async open(){
  if(this.card)return;
  try{
   if(!customElements.get('hestia-keeper-card'))await import(/* @vite-ignore */ CARD);
   await customElements.whenDefined('hestia-keeper-card');
   const card=document.createElement('hestia-keeper-card') as Card;
   card.setConfig({shape:'screen',quality:'smooth'});card.hass=this.hass;
   card.addEventListener('keeper-scenes',()=>{this.scenes=card.scenes;});
   this.card=card;this.requestUpdate();
  }catch(e){this.refuse(e);}
 }
 private async choose(change:Partial<Settings>){
  this.failed=undefined;
  try{await this.hass!.callWS({type:'hestia_keeper/set_settings',...change});}catch(e){this.refuse(e);}
  await this.load();
 }
 private play(scene?:string){this.card?.play(scene);this.card?.scrollIntoView({behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth',block:'center'});}

 render(){
  const page=(this.route?.path??'').replace(/^\//,'').split('/')[0];
  return html`<main>${this.failed?noteBox(t('Cela n’a pas marché'),this.failed):nothing}
   ${page==='reglages'?this.settingsPage():page==='a-propos'?this.about():this.story()}</main>`;
 }

 private story():TemplateResult{
  const source=this.view?.source,shelf=(n:number,title:string)=>{const found=this.scenes.filter(s=>s.shelf===n);
   return found.length?listSection(title,html`<div class="scenes">${found.map(s=>html`<button type="button" @click=${()=>this.play(s.name)}>${t(s.title)}</button>`)}</div>`):nothing;};
  return html`${pageHead({title:t('Veilleur malgré lui'),subtitle:t('Il n’a qu’une chose à faire : garder le phare allumé.'),
    actions:[{label:t('Scénette suivante'),onClick:()=>this.play(),disabled:!this.scenes.length}]})}
   <div class="story">${this.card??nothing}</div>
   ${this.view?listSection(t('Le temps sur l’île'),[source?listRow({label:source.name,sub:source.kind==='hestia'?t('Lu dans Hestia Weather'):t('Lu dans une entité météo de Home Assistant'),value:source.condition?sky()[source.condition]:t('pas encore connu')})
     :listRow({label:t('Aucune météo trouvée'),sub:t('Le ciel de l’île reste calme. Installez Hestia Weather, ou une intégration météo.'),level:'todo'})]):nothing}
   ${shelf(2,t('Sa petite vie'))}${shelf(0,t('Petites pannes'))}${shelf(1,t('Grosses catastrophes'))}`;
 }

 private settingsPage():TemplateResult{
  const s=this.settings;
  if(!s)return html`${pageHead({title:t('Réglages')})}`;
  const pick=(label:string,value:string|null,options:[string,string][],set:(v:string|null)=>void)=>html`<select aria-label=${label} @change=${(e:Event)=>set((e.target as HTMLSelectElement).value||null)}>
   ${options.map(([v,l])=>html`<option value=${v} ?selected=${v===(value??'')}>${l}</option>`)}</select>`;
  const first=t('Automatique');
  return html`${pageHead({title:t('Réglages'),subtitle:t('D’où vient le temps qu’il fait sur l’île.')})}
   ${listSection(t('La météo'),[s.places.length
    ?listRow({label:t('Lieu de Hestia Weather'),sub:t('Une carte peut suivre un autre lieu, dans ses propres réglages.'),value:pick(t('Lieu de Hestia Weather'),s.place,[['',first],...s.places.map(p=>[p.entry_id,p.title] as [string,string])],place=>void this.choose({place}))})
    :s.entities.length?listRow({label:t('Entité météo'),sub:t('Hestia Weather n’est pas là : le Veilleur lit une entité météo de Home Assistant.'),value:pick(t('Entité météo'),s.weather_entity,[['',first],...s.entities.map(e=>[e.entity_id,e.name] as [string,string])],weather_entity=>void this.choose({weather_entity}))})
    :listRow({label:t('Aucune météo trouvée'),sub:t('Le ciel de l’île reste calme. Installez Hestia Weather, ou une intégration météo.'),level:'todo'})])}`;
 }

 private about():TemplateResult{
  return aboutPage({name:t('Veilleur malgré lui'),versions:[[t('Veilleur malgré lui'),VERSION],[t('Socle commun'),SOCLE.join('.')]],repository:REPO,card:t('Tableau de bord → Ajouter une carte → Veilleur malgré lui')});
 }
}
