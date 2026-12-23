// What the card sends to the game.
import test from 'node:test';
import assert from 'node:assert/strict';
Object.assign(globalThis,{HTMLElement:class{},customElements:{get:()=>1},document:{querySelector:()=>null}});
const {message}=await import('../src/card.js');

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
