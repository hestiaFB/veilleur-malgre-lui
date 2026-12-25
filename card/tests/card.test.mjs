// What the card sends to the game.
import test from 'node:test';
import assert from 'node:assert/strict';
Object.assign(globalThis,{HTMLElement:class{},customElements:{get:()=>1},document:{querySelector:()=>null}});
const {message,headline,fitted,shelves,nowPlaying}=await import('../src/card.js');

const home={latitude:45.123456,longitude:3.987654};
test('the air, the length and the place, on one line',()=>{
 assert.equal(message({nuages:.3,pluie:1.2},home,2.5),'nuages 0.3,pluie 1.2,duree 150,latitude 45.1,longitude 4.0');
});
test('the length stays within one and five minutes',()=>{
 assert.match(message({},home,12),/duree 300/);assert.match(message({},home,undefined),/duree 180/);
});
test('nothing known of the home, nothing invented',()=>{
 assert.equal(message({},undefined,3),'duree 180');
});

test('a chosen shape is kept, whatever the room',()=>{
 assert.deepEqual(fitted(1,500,0,1080),{width:500,height:500,above:0},'a column: the full width');
 assert.deepEqual(fitted(1,2096,0,1080),{width:976,height:976,above:0},'a wide dashboard: never taller than the window');
 assert.deepEqual(fitted(2,1664,1024,1080),{width:1664,height:832,above:96},'a panel view: in the middle');
 assert.deepEqual(fitted(1,374,504,844),{width:374,height:374,above:65},'a set number of rows');
});

const fr={locale:{language:'fr',time_format:'language'},localize:k=>k.endsWith('.clear-night')?'Nuit claire':''},evening=new Date(2026,11,23,18,53);
test('what Hestia Weather sums up, as its own banner writes it',()=>{
 assert.deepEqual(headline({place:'Port-Blanc',condition:'sunny',label:'Ensoleillé',icon:'mdi:weather-sunny',temperature:-5.6,low:-6,high:0,unit:'°C',bulletin:'Gel au petit matin (−6 °C).',season:{label:'C’est l’hiver',icon:'mdi:snowflake'}},fr,evening),
  {place:'Port-Blanc',date:'Mercredi 23 décembre',time:'18:53',words:'Ensoleillé',icon:'mdi:weather-sunny',temperature:'−5,6',unit:'°C',range:'−6 – 0°',bulletin:'Gel au petit matin (−6\u00a0°C).',season:'C’est l’hiver',seasonIcon:'mdi:snowflake'});
});
test('a mere weather entity: the words of Home Assistant, and nothing for what is unknown',()=>{
 const said=headline({place:'Ici',condition:'clear-night',label:null,icon:null,temperature:null,low:null,high:null,unit:'°C',bulletin:null,season:null},fr,evening);
 assert.deepEqual([said.words,said.icon,said.temperature,said.range,said.bulletin,said.season],['Nuit claire','mdi:weather-night','','','','']);
 assert.equal(headline({},fr,evening).words,'');
});
test('the time in the format chosen in Home Assistant',()=>{
 const at=(language,time_format)=>headline({},{locale:{language,time_format}},evening).time;
 assert.deepEqual([at('fr','12').replace(/\s/g,' '),at('en','24'),at('en','language').replace(/\s/g,' ')],['06:53 PM','18:53','06:53 PM']);
});

test('the scenes and what is playing, as the game tells them',()=>{
 assert.deepEqual(shelves('le_bois\tCouper du bois\t0\t10\t-,Gel\nvu_d_en_haut\tVu d\'en haut\t11\t0\t\n'),[
  {name:'le_bois',title:'Couper du bois',shelf:0,number:10,events:[null,'Gel']},{name:'vu_d_en_haut',title:'Vu d\'en haut',shelf:11,number:0,events:[]}]);
 assert.deepEqual(nowPlaying('1\tle_bois\tCouper du bois\t0\t10\t2\t3\t9\tPose(Hache, 1.5)\t4\tciel'),
  {state:1,name:'le_bois',title:'Couper du bois',shelf:0,number:10,event:2,step:3,steps:9,doing:'Pose(Hache, 1.5)',taps:4,tapped:'ciel'});
});
