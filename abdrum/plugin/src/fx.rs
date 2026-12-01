/* ------------------------------------------------------------
name: "ABDrumFX"
Code generated with Faust 2.70.3 (https://faust.grame.fr)
Compilation options: -lang rust -ct 1 -cn FxDsp -es 1 -mcd 16 -mdd 1024 -mdy 33 -single -ftz 0
------------------------------------------------------------ */

fn FxDsp_faustpower4_f(value: F32) -> F32 {
	return value * value * value * value;
}
fn FxDsp_faustpower2_f(value: F32) -> F32 {
	return value * value;
}

#[cfg_attr(feature = "default-boxed", derive(default_boxed::DefaultBoxed))]
#[repr(C)]
pub struct FxDsp {
	iVec0: [i32;2],
	fButton0: F32,
	fVec1: [F32;2],
	fSampleRate: i32,
	fConst0: F32,
	fConst1: F32,
	fHslider0: F32,
	fRec0: [F32;2],
	fHslider1: F32,
	fRec1: [F32;2],
	fHslider2: F32,
	fRec2: [F32;2],
	fHslider3: F32,
	fRec3: [F32;2],
	iRec4: [i32;2],
	fConst2: F32,
	fHslider4: F32,
	fRec5: [F32;2],
	fHslider5: F32,
	fRec6: [F32;2],
	fHslider6: F32,
	fRec7: [F32;2],
	iRec8: [i32;2],
	fHslider7: F32,
	fRec9: [F32;2],
	fHslider8: F32,
	fRec10: [F32;2],
	fHslider9: F32,
	fRec11: [F32;2],
	fHslider10: F32,
	fRec12: [F32;2],
	fEntry0: F32,
	fEntry1: F32,
	fHslider11: F32,
	fRec14: [F32;2],
	fHslider12: F32,
	fRec15: [F32;2],
	fHslider13: F32,
	fRec16: [F32;2],
	fHslider14: F32,
	fRec17: [F32;2],
	fHslider15: F32,
	fRec18: [F32;2],
	fHslider16: F32,
	fRec19: [F32;2],
	fHslider17: F32,
	fRec20: [F32;2],
	fHslider18: F32,
	fRec21: [F32;2],
	fHslider19: F32,
	fRec22: [F32;2],
	fHslider20: F32,
	fRec23: [F32;2],
	fConst3: F32,
	fConst4: F32,
	fRec25: [F32;2],
	fRec24: [F32;2],
	fTempPerm0: F32,
	fTempPerm1: F32,
	fConst5: F32,
	fTempPerm2: F32,
	fConst6: F32,
	fTempPerm3: F32,
	fTempPerm4: F32,
	fTempPerm5: F32,
	fTempPerm6: F32,
	fTempPerm7: F32,
	fTempPerm8: F32,
	fTempPerm9: F32,
	fTempPerm10: F32,
	fTempPerm11: F32,
	fTempPerm12: F32,
	fTempPerm13: F32,
	fTempPerm14: F32,
	fTempPerm15: F32,
	fTempPerm16: F32,
	fTempPerm17: F32,
	fTempPerm18: F32,
	fTempPerm19: F32,
	fTempPerm20: F32,
	fHslider21: F32,
	fRec37: [F32;2],
	fHslider22: F32,
	fRec38: [F32;2],
	fHslider23: F32,
	fRec36: [F32;2],
	fHslider24: F32,
	fRec39: [F32;2],
	fTempPerm21: F32,
	fTempPerm22: F32,
	fTempPerm23: F32,
	fTempPerm24: F32,
	fTempPerm25: F32,
	fTempPerm26: F32,
	fTempPerm27: F32,
	fTempPerm28: F32,
	fTempPerm29: F32,
	fTempPerm30: F32,
	fTempPerm31: F32,
	fTempPerm32: F32,
	fRec26: [F32;2],
	fTempPerm33: F32,
	fTempPerm34: F32,
	fTempPerm35: F32,
	fRec27: [F32;2],
	fTempPerm36: F32,
	fTempPerm37: F32,
	fTempPerm38: F32,
	fRec28: [F32;2],
	fTempPerm39: F32,
	fTempPerm40: F32,
	fRec29: [F32;2],
	fRec30: [F32;2],
	fRec31: [F32;2],
	fRec32: [F32;2],
	fRec33: [F32;2],
	fRec34: [F32;2],
	fTempPerm41: F32,
	fTempPerm42: F32,
	fTempPerm43: F32,
	fTempPerm44: F32,
	fTempPerm45: F32,
	fTempPerm46: F32,
	fTempPerm47: F32,
	fTempPerm48: F32,
	fTempPerm49: F32,
	fTempPerm50: F32,
	fTempPerm51: F32,
	fTempPerm52: F32,
	fTempPerm53: F32,
	fTempPerm54: F32,
	fTempPerm55: F32,
	fTempPerm56: F32,
	fTempPerm57: F32,
	fTempPerm58: F32,
	fTempPerm59: F32,
	fTempPerm60: F32,
	fTempPerm61: F32,
	fTempPerm62: F32,
	fTempPerm63: F32,
	fTempPerm64: F32,
	fTempPerm65: F32,
	fTempPerm66: F32,
	fTempPerm67: F32,
	fTempPerm68: F32,
	fTempPerm69: F32,
	fTempPerm70: F32,
	fTempPerm71: F32,
	fRec40: [F32;2],
	fTempPerm72: F32,
	fTempPerm73: F32,
	fTempPerm74: F32,
	fRec41: [F32;2],
	fTempPerm75: F32,
	fTempPerm76: F32,
	fRec42: [F32;2],
	fTempPerm77: F32,
	fTempPerm78: F32,
	fRec43: [F32;2],
	fRec44: [F32;2],
	fRec45: [F32;2],
	fRec46: [F32;2],
	fRec47: [F32;2],
	fRec48: [F32;2],
	fTempPerm79: F32,
	fTempPerm80: F32,
	fTempPerm81: F32,
	fTempPerm82: F32,
	fTempPerm83: F32,
	fTempPerm84: F32,
	fTempPerm85: F32,
	fTempPerm86: F32,
	fTempPerm87: F32,
	fTempPerm88: F32,
	fTempPerm89: F32,
	fTempPerm90: F32,
	fTempPerm91: F32,
	fTempPerm92: F32,
	fTempPerm93: F32,
	fTempPerm94: F32,
	fTempPerm95: F32,
	fTempPerm96: F32,
	fTempPerm97: F32,
	fTempPerm98: F32,
	fTempPerm99: F32,
	fTempPerm100: F32,
	fTempPerm101: F32,
	fTempPerm102: F32,
	fTempPerm103: F32,
	fTempPerm104: F32,
	fTempPerm105: F32,
	fTempPerm106: F32,
	fTempPerm107: F32,
	fTempPerm108: F32,
	fTempPerm109: F32,
	fTempPerm110: F32,
	fRec50: [F32;2],
	fTempPerm111: F32,
	fTempPerm112: F32,
	fTempPerm113: F32,
	fRec51: [F32;2],
	fTempPerm114: F32,
	fTempPerm115: F32,
	fRec52: [F32;2],
	fTempPerm116: F32,
	fTempPerm117: F32,
	fRec53: [F32;2],
	fRec54: [F32;2],
	fRec55: [F32;2],
	fRec56: [F32;2],
	fRec57: [F32;2],
	fRec58: [F32;2],
	fTempPerm118: F32,
	fVec2: [F32;2],
	fEntry2: F32,
	fConst7: F32,
	fRec64: [F32;2],
	fVec3: [F32;2],
	fRec63: [F32;2],
	fVec4: [F32;2],
	fTempPerm119: F32,
	fConst8: F32,
	fRec65: [F32;2],
	fTempPerm120: F32,
	fTempPerm121: F32,
	fTempPerm122: F32,
	fTempPerm123: F32,
	fTempPerm124: F32,
	fTempPerm125: F32,
	fTempPerm126: F32,
	fTempPerm127: F32,
	fTempPerm128: F32,
	fVec5: [F32;2],
	fRec62: [F32;2],
	fVec6: [F32;2],
	fRec61: [F32;2],
	fConst10: F32,
	fConst11: F32,
	fRec60: [F32;2],
	fVec7: [F32;2],
	fConst12: F32,
	fConst13: F32,
	fConst14: F32,
	fRec66: [F32;2],
	fConst15: F32,
	fConst16: F32,
	fConst17: F32,
	fRec67: [F32;2],
	fHslider25: F32,
	fRec68: [F32;2],
	IOTA0: i32,
	fConst18: F32,
	fConst19: F32,
	fConst20: F32,
	fConst21: F32,
	fVec8: [F32;2],
	fRec74: [F32;2],
	fRec73: [F32;2],
	fRec72: [F32;2],
	fRec71: [F32;2],
	fConst23: F32,
	fConst24: F32,
	fRec70: [F32;2],
	fRec69: [F32;8192],
	fTempPerm129: F32,
	fTempPerm130: F32,
	fTempPerm131: F32,
	fTempPerm132: F32,
	fTempPerm133: F32,
	fTempPerm134: F32,
	fTempPerm135: F32,
	fTempPerm136: F32,
	fTempPerm137: F32,
	fTempPerm138: F32,
	fTempPerm139: F32,
	fTempPerm140: F32,
	fTempPerm141: F32,
	fTempPerm142: F32,
	fTempPerm143: F32,
	fTempPerm144: F32,
	fTempPerm145: F32,
	fTempPerm146: F32,
	fTempPerm147: F32,
	fTempPerm148: F32,
	fTempPerm149: F32,
	fTempPerm150: F32,
	fTempPerm151: F32,
	fTempPerm152: F32,
	fTempPerm153: F32,
	fTempPerm154: F32,
	fTempPerm155: F32,
	fTempPerm156: F32,
	fTempPerm157: F32,
	fTempPerm158: F32,
	fTempPerm159: F32,
	fRec75: [F32;2],
	fTempPerm160: F32,
	fTempPerm161: F32,
	fTempPerm162: F32,
	fRec76: [F32;2],
	fTempPerm163: F32,
	fTempPerm164: F32,
	fTempPerm165: F32,
	fRec77: [F32;2],
	fTempPerm166: F32,
	fTempPerm167: F32,
	fRec78: [F32;2],
	fRec79: [F32;2],
	fRec80: [F32;2],
	fRec81: [F32;2],
	fRec82: [F32;2],
	fRec83: [F32;2],
	fTempPerm168: F32,
	fTempPerm169: F32,
	fTempPerm170: F32,
	fTempPerm171: F32,
	fTempPerm172: F32,
	fTempPerm173: F32,
	fTempPerm174: F32,
	fTempPerm175: F32,
	fTempPerm176: F32,
	fTempPerm177: F32,
	fTempPerm178: F32,
	fTempPerm179: F32,
	fTempPerm180: F32,
	fTempPerm181: F32,
	fTempPerm182: F32,
	fTempPerm183: F32,
	fTempPerm184: F32,
	fTempPerm185: F32,
	fTempPerm186: F32,
	fTempPerm187: F32,
	fTempPerm188: F32,
	fTempPerm189: F32,
	fTempPerm190: F32,
	fTempPerm191: F32,
	fTempPerm192: F32,
	fTempPerm193: F32,
	fTempPerm194: F32,
	fTempPerm195: F32,
	fTempPerm196: F32,
	fTempPerm197: F32,
	fTempPerm198: F32,
	fRec85: [F32;2],
	fTempPerm199: F32,
	fTempPerm200: F32,
	fTempPerm201: F32,
	fRec86: [F32;2],
	fTempPerm202: F32,
	fTempPerm203: F32,
	fRec87: [F32;2],
	fTempPerm204: F32,
	fTempPerm205: F32,
	fRec88: [F32;2],
	fRec89: [F32;2],
	fRec90: [F32;2],
	fRec91: [F32;2],
	fRec92: [F32;2],
	fRec93: [F32;2],
	fTempPerm206: F32,
	fTempPerm207: F32,
	fTempPerm208: F32,
	fTempPerm209: F32,
	fTempPerm210: F32,
	fTempPerm211: F32,
	fTempPerm212: F32,
	fTempPerm213: F32,
	fTempPerm214: F32,
	fTempPerm215: F32,
	fTempPerm216: F32,
	fTempPerm217: F32,
	fTempPerm218: F32,
	fTempPerm219: F32,
	fTempPerm220: F32,
	fTempPerm221: F32,
	fTempPerm222: F32,
	fTempPerm223: F32,
	fTempPerm224: F32,
	fTempPerm225: F32,
	fTempPerm226: F32,
	fTempPerm227: F32,
	fTempPerm228: F32,
	fTempPerm229: F32,
	fTempPerm230: F32,
	fTempPerm231: F32,
	fTempPerm232: F32,
	fTempPerm233: F32,
	fTempPerm234: F32,
	fTempPerm235: F32,
	fTempPerm236: F32,
	fRec95: [F32;2],
	fTempPerm237: F32,
	fTempPerm238: F32,
	fTempPerm239: F32,
	fRec96: [F32;2],
	fTempPerm240: F32,
	fTempPerm241: F32,
	fRec97: [F32;2],
	fTempPerm242: F32,
	fTempPerm243: F32,
	fRec98: [F32;2],
	fRec99: [F32;2],
	fRec100: [F32;2],
	fRec101: [F32;2],
	fRec102: [F32;2],
	fRec103: [F32;2],
	fTempPerm244: F32,
	fEntry3: F32,
	fConst25: F32,
	fRec13: [F32;2],
	fTempPerm245: F32,
	fTempPerm246: F32,
	fConst26: F32,
	fTempPerm247: F32,
	fRec105: [F32;2],
	fTempPerm248: F32,
}

impl FaustDsp for FxDsp {
	type T = F32;
		
	fn new() -> FxDsp { 
		FxDsp {
			iVec0: [0;2],
			fButton0: 0.0,
			fVec1: [0.0;2],
			fSampleRate: 0,
			fConst0: 0.0,
			fConst1: 0.0,
			fHslider0: 0.0,
			fRec0: [0.0;2],
			fHslider1: 0.0,
			fRec1: [0.0;2],
			fHslider2: 0.0,
			fRec2: [0.0;2],
			fHslider3: 0.0,
			fRec3: [0.0;2],
			iRec4: [0;2],
			fConst2: 0.0,
			fHslider4: 0.0,
			fRec5: [0.0;2],
			fHslider5: 0.0,
			fRec6: [0.0;2],
			fHslider6: 0.0,
			fRec7: [0.0;2],
			iRec8: [0;2],
			fHslider7: 0.0,
			fRec9: [0.0;2],
			fHslider8: 0.0,
			fRec10: [0.0;2],
			fHslider9: 0.0,
			fRec11: [0.0;2],
			fHslider10: 0.0,
			fRec12: [0.0;2],
			fEntry0: 0.0,
			fEntry1: 0.0,
			fHslider11: 0.0,
			fRec14: [0.0;2],
			fHslider12: 0.0,
			fRec15: [0.0;2],
			fHslider13: 0.0,
			fRec16: [0.0;2],
			fHslider14: 0.0,
			fRec17: [0.0;2],
			fHslider15: 0.0,
			fRec18: [0.0;2],
			fHslider16: 0.0,
			fRec19: [0.0;2],
			fHslider17: 0.0,
			fRec20: [0.0;2],
			fHslider18: 0.0,
			fRec21: [0.0;2],
			fHslider19: 0.0,
			fRec22: [0.0;2],
			fHslider20: 0.0,
			fRec23: [0.0;2],
			fConst3: 0.0,
			fConst4: 0.0,
			fRec25: [0.0;2],
			fRec24: [0.0;2],
			fTempPerm0: 0.0,
			fTempPerm1: 0.0,
			fConst5: 0.0,
			fTempPerm2: 0.0,
			fConst6: 0.0,
			fTempPerm3: 0.0,
			fTempPerm4: 0.0,
			fTempPerm5: 0.0,
			fTempPerm6: 0.0,
			fTempPerm7: 0.0,
			fTempPerm8: 0.0,
			fTempPerm9: 0.0,
			fTempPerm10: 0.0,
			fTempPerm11: 0.0,
			fTempPerm12: 0.0,
			fTempPerm13: 0.0,
			fTempPerm14: 0.0,
			fTempPerm15: 0.0,
			fTempPerm16: 0.0,
			fTempPerm17: 0.0,
			fTempPerm18: 0.0,
			fTempPerm19: 0.0,
			fTempPerm20: 0.0,
			fHslider21: 0.0,
			fRec37: [0.0;2],
			fHslider22: 0.0,
			fRec38: [0.0;2],
			fHslider23: 0.0,
			fRec36: [0.0;2],
			fHslider24: 0.0,
			fRec39: [0.0;2],
			fTempPerm21: 0.0,
			fTempPerm22: 0.0,
			fTempPerm23: 0.0,
			fTempPerm24: 0.0,
			fTempPerm25: 0.0,
			fTempPerm26: 0.0,
			fTempPerm27: 0.0,
			fTempPerm28: 0.0,
			fTempPerm29: 0.0,
			fTempPerm30: 0.0,
			fTempPerm31: 0.0,
			fTempPerm32: 0.0,
			fRec26: [0.0;2],
			fTempPerm33: 0.0,
			fTempPerm34: 0.0,
			fTempPerm35: 0.0,
			fRec27: [0.0;2],
			fTempPerm36: 0.0,
			fTempPerm37: 0.0,
			fTempPerm38: 0.0,
			fRec28: [0.0;2],
			fTempPerm39: 0.0,
			fTempPerm40: 0.0,
			fRec29: [0.0;2],
			fRec30: [0.0;2],
			fRec31: [0.0;2],
			fRec32: [0.0;2],
			fRec33: [0.0;2],
			fRec34: [0.0;2],
			fTempPerm41: 0.0,
			fTempPerm42: 0.0,
			fTempPerm43: 0.0,
			fTempPerm44: 0.0,
			fTempPerm45: 0.0,
			fTempPerm46: 0.0,
			fTempPerm47: 0.0,
			fTempPerm48: 0.0,
			fTempPerm49: 0.0,
			fTempPerm50: 0.0,
			fTempPerm51: 0.0,
			fTempPerm52: 0.0,
			fTempPerm53: 0.0,
			fTempPerm54: 0.0,
			fTempPerm55: 0.0,
			fTempPerm56: 0.0,
			fTempPerm57: 0.0,
			fTempPerm58: 0.0,
			fTempPerm59: 0.0,
			fTempPerm60: 0.0,
			fTempPerm61: 0.0,
			fTempPerm62: 0.0,
			fTempPerm63: 0.0,
			fTempPerm64: 0.0,
			fTempPerm65: 0.0,
			fTempPerm66: 0.0,
			fTempPerm67: 0.0,
			fTempPerm68: 0.0,
			fTempPerm69: 0.0,
			fTempPerm70: 0.0,
			fTempPerm71: 0.0,
			fRec40: [0.0;2],
			fTempPerm72: 0.0,
			fTempPerm73: 0.0,
			fTempPerm74: 0.0,
			fRec41: [0.0;2],
			fTempPerm75: 0.0,
			fTempPerm76: 0.0,
			fRec42: [0.0;2],
			fTempPerm77: 0.0,
			fTempPerm78: 0.0,
			fRec43: [0.0;2],
			fRec44: [0.0;2],
			fRec45: [0.0;2],
			fRec46: [0.0;2],
			fRec47: [0.0;2],
			fRec48: [0.0;2],
			fTempPerm79: 0.0,
			fTempPerm80: 0.0,
			fTempPerm81: 0.0,
			fTempPerm82: 0.0,
			fTempPerm83: 0.0,
			fTempPerm84: 0.0,
			fTempPerm85: 0.0,
			fTempPerm86: 0.0,
			fTempPerm87: 0.0,
			fTempPerm88: 0.0,
			fTempPerm89: 0.0,
			fTempPerm90: 0.0,
			fTempPerm91: 0.0,
			fTempPerm92: 0.0,
			fTempPerm93: 0.0,
			fTempPerm94: 0.0,
			fTempPerm95: 0.0,
			fTempPerm96: 0.0,
			fTempPerm97: 0.0,
			fTempPerm98: 0.0,
			fTempPerm99: 0.0,
			fTempPerm100: 0.0,
			fTempPerm101: 0.0,
			fTempPerm102: 0.0,
			fTempPerm103: 0.0,
			fTempPerm104: 0.0,
			fTempPerm105: 0.0,
			fTempPerm106: 0.0,
			fTempPerm107: 0.0,
			fTempPerm108: 0.0,
			fTempPerm109: 0.0,
			fTempPerm110: 0.0,
			fRec50: [0.0;2],
			fTempPerm111: 0.0,
			fTempPerm112: 0.0,
			fTempPerm113: 0.0,
			fRec51: [0.0;2],
			fTempPerm114: 0.0,
			fTempPerm115: 0.0,
			fRec52: [0.0;2],
			fTempPerm116: 0.0,
			fTempPerm117: 0.0,
			fRec53: [0.0;2],
			fRec54: [0.0;2],
			fRec55: [0.0;2],
			fRec56: [0.0;2],
			fRec57: [0.0;2],
			fRec58: [0.0;2],
			fTempPerm118: 0.0,
			fVec2: [0.0;2],
			fEntry2: 0.0,
			fConst7: 0.0,
			fRec64: [0.0;2],
			fVec3: [0.0;2],
			fRec63: [0.0;2],
			fVec4: [0.0;2],
			fTempPerm119: 0.0,
			fConst8: 0.0,
			fRec65: [0.0;2],
			fTempPerm120: 0.0,
			fTempPerm121: 0.0,
			fTempPerm122: 0.0,
			fTempPerm123: 0.0,
			fTempPerm124: 0.0,
			fTempPerm125: 0.0,
			fTempPerm126: 0.0,
			fTempPerm127: 0.0,
			fTempPerm128: 0.0,
			fVec5: [0.0;2],
			fRec62: [0.0;2],
			fVec6: [0.0;2],
			fRec61: [0.0;2],
			fConst10: 0.0,
			fConst11: 0.0,
			fRec60: [0.0;2],
			fVec7: [0.0;2],
			fConst12: 0.0,
			fConst13: 0.0,
			fConst14: 0.0,
			fRec66: [0.0;2],
			fConst15: 0.0,
			fConst16: 0.0,
			fConst17: 0.0,
			fRec67: [0.0;2],
			fHslider25: 0.0,
			fRec68: [0.0;2],
			IOTA0: 0,
			fConst18: 0.0,
			fConst19: 0.0,
			fConst20: 0.0,
			fConst21: 0.0,
			fVec8: [0.0;2],
			fRec74: [0.0;2],
			fRec73: [0.0;2],
			fRec72: [0.0;2],
			fRec71: [0.0;2],
			fConst23: 0.0,
			fConst24: 0.0,
			fRec70: [0.0;2],
			fRec69: [0.0;8192],
			fTempPerm129: 0.0,
			fTempPerm130: 0.0,
			fTempPerm131: 0.0,
			fTempPerm132: 0.0,
			fTempPerm133: 0.0,
			fTempPerm134: 0.0,
			fTempPerm135: 0.0,
			fTempPerm136: 0.0,
			fTempPerm137: 0.0,
			fTempPerm138: 0.0,
			fTempPerm139: 0.0,
			fTempPerm140: 0.0,
			fTempPerm141: 0.0,
			fTempPerm142: 0.0,
			fTempPerm143: 0.0,
			fTempPerm144: 0.0,
			fTempPerm145: 0.0,
			fTempPerm146: 0.0,
			fTempPerm147: 0.0,
			fTempPerm148: 0.0,
			fTempPerm149: 0.0,
			fTempPerm150: 0.0,
			fTempPerm151: 0.0,
			fTempPerm152: 0.0,
			fTempPerm153: 0.0,
			fTempPerm154: 0.0,
			fTempPerm155: 0.0,
			fTempPerm156: 0.0,
			fTempPerm157: 0.0,
			fTempPerm158: 0.0,
			fTempPerm159: 0.0,
			fRec75: [0.0;2],
			fTempPerm160: 0.0,
			fTempPerm161: 0.0,
			fTempPerm162: 0.0,
			fRec76: [0.0;2],
			fTempPerm163: 0.0,
			fTempPerm164: 0.0,
			fTempPerm165: 0.0,
			fRec77: [0.0;2],
			fTempPerm166: 0.0,
			fTempPerm167: 0.0,
			fRec78: [0.0;2],
			fRec79: [0.0;2],
			fRec80: [0.0;2],
			fRec81: [0.0;2],
			fRec82: [0.0;2],
			fRec83: [0.0;2],
			fTempPerm168: 0.0,
			fTempPerm169: 0.0,
			fTempPerm170: 0.0,
			fTempPerm171: 0.0,
			fTempPerm172: 0.0,
			fTempPerm173: 0.0,
			fTempPerm174: 0.0,
			fTempPerm175: 0.0,
			fTempPerm176: 0.0,
			fTempPerm177: 0.0,
			fTempPerm178: 0.0,
			fTempPerm179: 0.0,
			fTempPerm180: 0.0,
			fTempPerm181: 0.0,
			fTempPerm182: 0.0,
			fTempPerm183: 0.0,
			fTempPerm184: 0.0,
			fTempPerm185: 0.0,
			fTempPerm186: 0.0,
			fTempPerm187: 0.0,
			fTempPerm188: 0.0,
			fTempPerm189: 0.0,
			fTempPerm190: 0.0,
			fTempPerm191: 0.0,
			fTempPerm192: 0.0,
			fTempPerm193: 0.0,
			fTempPerm194: 0.0,
			fTempPerm195: 0.0,
			fTempPerm196: 0.0,
			fTempPerm197: 0.0,
			fTempPerm198: 0.0,
			fRec85: [0.0;2],
			fTempPerm199: 0.0,
			fTempPerm200: 0.0,
			fTempPerm201: 0.0,
			fRec86: [0.0;2],
			fTempPerm202: 0.0,
			fTempPerm203: 0.0,
			fRec87: [0.0;2],
			fTempPerm204: 0.0,
			fTempPerm205: 0.0,
			fRec88: [0.0;2],
			fRec89: [0.0;2],
			fRec90: [0.0;2],
			fRec91: [0.0;2],
			fRec92: [0.0;2],
			fRec93: [0.0;2],
			fTempPerm206: 0.0,
			fTempPerm207: 0.0,
			fTempPerm208: 0.0,
			fTempPerm209: 0.0,
			fTempPerm210: 0.0,
			fTempPerm211: 0.0,
			fTempPerm212: 0.0,
			fTempPerm213: 0.0,
			fTempPerm214: 0.0,
			fTempPerm215: 0.0,
			fTempPerm216: 0.0,
			fTempPerm217: 0.0,
			fTempPerm218: 0.0,
			fTempPerm219: 0.0,
			fTempPerm220: 0.0,
			fTempPerm221: 0.0,
			fTempPerm222: 0.0,
			fTempPerm223: 0.0,
			fTempPerm224: 0.0,
			fTempPerm225: 0.0,
			fTempPerm226: 0.0,
			fTempPerm227: 0.0,
			fTempPerm228: 0.0,
			fTempPerm229: 0.0,
			fTempPerm230: 0.0,
			fTempPerm231: 0.0,
			fTempPerm232: 0.0,
			fTempPerm233: 0.0,
			fTempPerm234: 0.0,
			fTempPerm235: 0.0,
			fTempPerm236: 0.0,
			fRec95: [0.0;2],
			fTempPerm237: 0.0,
			fTempPerm238: 0.0,
			fTempPerm239: 0.0,
			fRec96: [0.0;2],
			fTempPerm240: 0.0,
			fTempPerm241: 0.0,
			fRec97: [0.0;2],
			fTempPerm242: 0.0,
			fTempPerm243: 0.0,
			fRec98: [0.0;2],
			fRec99: [0.0;2],
			fRec100: [0.0;2],
			fRec101: [0.0;2],
			fRec102: [0.0;2],
			fRec103: [0.0;2],
			fTempPerm244: 0.0,
			fEntry3: 0.0,
			fConst25: 0.0,
			fRec13: [0.0;2],
			fTempPerm245: 0.0,
			fTempPerm246: 0.0,
			fConst26: 0.0,
			fTempPerm247: 0.0,
			fRec105: [0.0;2],
			fTempPerm248: 0.0,
		}
	}
	fn metadata(&self, m: &mut dyn Meta) { 
		m.declare("basics.lib/name", r"Faust Basic Element Library");
		m.declare("basics.lib/sAndH:author", r"Romain Michon");
		m.declare("basics.lib/tabulateNd", r"Copyright (C) 2023 Bart Brouns <bart@magnetophon.nl>");
		m.declare("basics.lib/version", r"1.12.0");
		m.declare("compile_options", r"-lang rust -ct 1 -cn FxDsp -es 1 -mcd 16 -mdd 1024 -mdy 33 -single -ftz 0");
		m.declare("core.lib/name", r"abdication-core");
		m.declare("core.lib/version", r"0.1");
		m.declare("delays.lib/name", r"Faust Delay Library");
		m.declare("delays.lib/version", r"1.1.0");
		m.declare("drum.lib/name", r"abdrum-layers");
		m.declare("drum.lib/version", r"0.1");
		m.declare("filename", r"plugin-fx.dsp");
		m.declare("filters.lib/highpass:author", r"Julius O. Smith III");
		m.declare("filters.lib/highpass:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/lowpass0_highpass1", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/lowpass0_highpass1:author", r"Julius O. Smith III");
		m.declare("filters.lib/lowpass:author", r"Julius O. Smith III");
		m.declare("filters.lib/lowpass:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/lowpass:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/name", r"Faust Filters Library");
		m.declare("filters.lib/tf1:author", r"Julius O. Smith III");
		m.declare("filters.lib/tf1:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/tf1:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/tf1s:author", r"Julius O. Smith III");
		m.declare("filters.lib/tf1s:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/tf1s:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/version", r"1.3.0");
		m.declare("fx.lib/name", r"abdrum-fx");
		m.declare("fx.lib/version", r"0.1");
		m.declare("maths.lib/author", r"GRAME");
		m.declare("maths.lib/copyright", r"GRAME");
		m.declare("maths.lib/license", r"LGPL with exception");
		m.declare("maths.lib/name", r"Faust Math Library");
		m.declare("maths.lib/version", r"2.7.0");
		m.declare("name", r"ABDrumFX");
		m.declare("oscillators.lib/lf_sawpos:author", r"Bart Brouns, revised by Stéphane Letz");
		m.declare("oscillators.lib/lf_sawpos:licence", r"STK-4.3");
		m.declare("oscillators.lib/name", r"Faust Oscillator Library");
		m.declare("oscillators.lib/version", r"1.5.0");
		m.declare("platform.lib/name", r"Generic Platform Library");
		m.declare("platform.lib/version", r"1.3.0");
		m.declare("signals.lib/name", r"Faust Signal Routing Library");
		m.declare("signals.lib/version", r"1.5.0");
	}

	fn get_sample_rate(&self) -> i32 {
		return self.fSampleRate;
	}
	fn get_num_inputs(&self) -> i32 {
		return 1;
	}
	fn get_num_outputs(&self) -> i32 {
		return 1;
	}
	
	fn class_init(sample_rate: i32) {
	}
	fn instance_reset_params(&mut self) {
		self.fButton0 = 0.0;
		self.fHslider0 = 0.0;
		self.fHslider1 = 0.0;
		self.fHslider2 = 3e+02;
		self.fHslider3 = 0.0;
		self.fHslider4 = 0.5;
		self.fHslider5 = 1.0;
		self.fHslider6 = 0.5;
		self.fHslider7 = 0.0;
		self.fHslider8 = 2e+03;
		self.fHslider9 = 0.0;
		self.fHslider10 = 0.0;
		self.fEntry0 = 0.0;
		self.fEntry1 = 0.0;
		self.fHslider11 = 0.0;
		self.fHslider12 = 2e+04;
		self.fHslider13 = 0.0;
		self.fHslider14 = 0.0;
		self.fHslider15 = 0.0;
		self.fHslider16 = 0.0;
		self.fHslider17 = 0.0;
		self.fHslider18 = 0.0;
		self.fHslider19 = 0.0;
		self.fHslider20 = 0.0;
		self.fHslider21 = 0.0;
		self.fHslider22 = 0.33;
		self.fHslider23 = 0.0;
		self.fHslider24 = 0.0;
		self.fEntry2 = 0.0;
		self.fHslider25 = 5e+01;
		self.fEntry3 = 2.0;
	}
	fn instance_clear(&mut self) {
		for l0 in 0..2 {
			self.iVec0[l0 as usize] = 0;
		}
		for l1 in 0..2 {
			self.fVec1[l1 as usize] = 0.0;
		}
		for l2 in 0..2 {
			self.fRec0[l2 as usize] = 0.0;
		}
		for l3 in 0..2 {
			self.fRec1[l3 as usize] = 0.0;
		}
		for l4 in 0..2 {
			self.fRec2[l4 as usize] = 0.0;
		}
		for l5 in 0..2 {
			self.fRec3[l5 as usize] = 0.0;
		}
		for l6 in 0..2 {
			self.iRec4[l6 as usize] = 0;
		}
		for l7 in 0..2 {
			self.fRec5[l7 as usize] = 0.0;
		}
		for l8 in 0..2 {
			self.fRec6[l8 as usize] = 0.0;
		}
		for l9 in 0..2 {
			self.fRec7[l9 as usize] = 0.0;
		}
		for l10 in 0..2 {
			self.iRec8[l10 as usize] = 0;
		}
		for l11 in 0..2 {
			self.fRec9[l11 as usize] = 0.0;
		}
		for l12 in 0..2 {
			self.fRec10[l12 as usize] = 0.0;
		}
		for l13 in 0..2 {
			self.fRec11[l13 as usize] = 0.0;
		}
		for l14 in 0..2 {
			self.fRec12[l14 as usize] = 0.0;
		}
		for l15 in 0..2 {
			self.fRec14[l15 as usize] = 0.0;
		}
		for l16 in 0..2 {
			self.fRec15[l16 as usize] = 0.0;
		}
		for l17 in 0..2 {
			self.fRec16[l17 as usize] = 0.0;
		}
		for l18 in 0..2 {
			self.fRec17[l18 as usize] = 0.0;
		}
		for l19 in 0..2 {
			self.fRec18[l19 as usize] = 0.0;
		}
		for l20 in 0..2 {
			self.fRec19[l20 as usize] = 0.0;
		}
		for l21 in 0..2 {
			self.fRec20[l21 as usize] = 0.0;
		}
		for l22 in 0..2 {
			self.fRec21[l22 as usize] = 0.0;
		}
		for l23 in 0..2 {
			self.fRec22[l23 as usize] = 0.0;
		}
		for l24 in 0..2 {
			self.fRec23[l24 as usize] = 0.0;
		}
		for l25 in 0..2 {
			self.fRec25[l25 as usize] = 0.0;
		}
		for l26 in 0..2 {
			self.fRec24[l26 as usize] = 0.0;
		}
		self.fTempPerm0 = 0.0;
		self.fTempPerm1 = 0.0;
		self.fTempPerm2 = 0.0;
		self.fTempPerm3 = 0.0;
		self.fTempPerm4 = 0.0;
		self.fTempPerm5 = 0.0;
		self.fTempPerm6 = 0.0;
		self.fTempPerm7 = 0.0;
		self.fTempPerm8 = 0.0;
		self.fTempPerm9 = 0.0;
		self.fTempPerm10 = 0.0;
		self.fTempPerm11 = 0.0;
		self.fTempPerm12 = 0.0;
		self.fTempPerm13 = 0.0;
		self.fTempPerm14 = 0.0;
		self.fTempPerm15 = 0.0;
		self.fTempPerm16 = 0.0;
		self.fTempPerm17 = 0.0;
		self.fTempPerm18 = 0.0;
		self.fTempPerm19 = 0.0;
		self.fTempPerm20 = 0.0;
		for l27 in 0..2 {
			self.fRec37[l27 as usize] = 0.0;
		}
		for l28 in 0..2 {
			self.fRec38[l28 as usize] = 0.0;
		}
		for l29 in 0..2 {
			self.fRec36[l29 as usize] = 0.0;
		}
		for l30 in 0..2 {
			self.fRec39[l30 as usize] = 0.0;
		}
		self.fTempPerm21 = 0.0;
		self.fTempPerm22 = 0.0;
		self.fTempPerm23 = 0.0;
		self.fTempPerm24 = 0.0;
		self.fTempPerm25 = 0.0;
		self.fTempPerm26 = 0.0;
		self.fTempPerm27 = 0.0;
		self.fTempPerm28 = 0.0;
		self.fTempPerm29 = 0.0;
		self.fTempPerm30 = 0.0;
		self.fTempPerm31 = 0.0;
		self.fTempPerm32 = 0.0;
		for l31 in 0..2 {
			self.fRec26[l31 as usize] = 0.0;
		}
		self.fTempPerm33 = 0.0;
		self.fTempPerm34 = 0.0;
		self.fTempPerm35 = 0.0;
		for l32 in 0..2 {
			self.fRec27[l32 as usize] = 0.0;
		}
		self.fTempPerm36 = 0.0;
		self.fTempPerm37 = 0.0;
		self.fTempPerm38 = 0.0;
		for l33 in 0..2 {
			self.fRec28[l33 as usize] = 0.0;
		}
		self.fTempPerm39 = 0.0;
		self.fTempPerm40 = 0.0;
		for l34 in 0..2 {
			self.fRec29[l34 as usize] = 0.0;
		}
		for l35 in 0..2 {
			self.fRec30[l35 as usize] = 0.0;
		}
		for l36 in 0..2 {
			self.fRec31[l36 as usize] = 0.0;
		}
		for l37 in 0..2 {
			self.fRec32[l37 as usize] = 0.0;
		}
		for l38 in 0..2 {
			self.fRec33[l38 as usize] = 0.0;
		}
		for l39 in 0..2 {
			self.fRec34[l39 as usize] = 0.0;
		}
		self.fTempPerm41 = 0.0;
		self.fTempPerm42 = 0.0;
		self.fTempPerm43 = 0.0;
		self.fTempPerm44 = 0.0;
		self.fTempPerm45 = 0.0;
		self.fTempPerm46 = 0.0;
		self.fTempPerm47 = 0.0;
		self.fTempPerm48 = 0.0;
		self.fTempPerm49 = 0.0;
		self.fTempPerm50 = 0.0;
		self.fTempPerm51 = 0.0;
		self.fTempPerm52 = 0.0;
		self.fTempPerm53 = 0.0;
		self.fTempPerm54 = 0.0;
		self.fTempPerm55 = 0.0;
		self.fTempPerm56 = 0.0;
		self.fTempPerm57 = 0.0;
		self.fTempPerm58 = 0.0;
		self.fTempPerm59 = 0.0;
		self.fTempPerm60 = 0.0;
		self.fTempPerm61 = 0.0;
		self.fTempPerm62 = 0.0;
		self.fTempPerm63 = 0.0;
		self.fTempPerm64 = 0.0;
		self.fTempPerm65 = 0.0;
		self.fTempPerm66 = 0.0;
		self.fTempPerm67 = 0.0;
		self.fTempPerm68 = 0.0;
		self.fTempPerm69 = 0.0;
		self.fTempPerm70 = 0.0;
		self.fTempPerm71 = 0.0;
		for l40 in 0..2 {
			self.fRec40[l40 as usize] = 0.0;
		}
		self.fTempPerm72 = 0.0;
		self.fTempPerm73 = 0.0;
		self.fTempPerm74 = 0.0;
		for l41 in 0..2 {
			self.fRec41[l41 as usize] = 0.0;
		}
		self.fTempPerm75 = 0.0;
		self.fTempPerm76 = 0.0;
		for l42 in 0..2 {
			self.fRec42[l42 as usize] = 0.0;
		}
		self.fTempPerm77 = 0.0;
		self.fTempPerm78 = 0.0;
		for l43 in 0..2 {
			self.fRec43[l43 as usize] = 0.0;
		}
		for l44 in 0..2 {
			self.fRec44[l44 as usize] = 0.0;
		}
		for l45 in 0..2 {
			self.fRec45[l45 as usize] = 0.0;
		}
		for l46 in 0..2 {
			self.fRec46[l46 as usize] = 0.0;
		}
		for l47 in 0..2 {
			self.fRec47[l47 as usize] = 0.0;
		}
		for l48 in 0..2 {
			self.fRec48[l48 as usize] = 0.0;
		}
		self.fTempPerm79 = 0.0;
		self.fTempPerm80 = 0.0;
		self.fTempPerm81 = 0.0;
		self.fTempPerm82 = 0.0;
		self.fTempPerm83 = 0.0;
		self.fTempPerm84 = 0.0;
		self.fTempPerm85 = 0.0;
		self.fTempPerm86 = 0.0;
		self.fTempPerm87 = 0.0;
		self.fTempPerm88 = 0.0;
		self.fTempPerm89 = 0.0;
		self.fTempPerm90 = 0.0;
		self.fTempPerm91 = 0.0;
		self.fTempPerm92 = 0.0;
		self.fTempPerm93 = 0.0;
		self.fTempPerm94 = 0.0;
		self.fTempPerm95 = 0.0;
		self.fTempPerm96 = 0.0;
		self.fTempPerm97 = 0.0;
		self.fTempPerm98 = 0.0;
		self.fTempPerm99 = 0.0;
		self.fTempPerm100 = 0.0;
		self.fTempPerm101 = 0.0;
		self.fTempPerm102 = 0.0;
		self.fTempPerm103 = 0.0;
		self.fTempPerm104 = 0.0;
		self.fTempPerm105 = 0.0;
		self.fTempPerm106 = 0.0;
		self.fTempPerm107 = 0.0;
		self.fTempPerm108 = 0.0;
		self.fTempPerm109 = 0.0;
		self.fTempPerm110 = 0.0;
		for l49 in 0..2 {
			self.fRec50[l49 as usize] = 0.0;
		}
		self.fTempPerm111 = 0.0;
		self.fTempPerm112 = 0.0;
		self.fTempPerm113 = 0.0;
		for l50 in 0..2 {
			self.fRec51[l50 as usize] = 0.0;
		}
		self.fTempPerm114 = 0.0;
		self.fTempPerm115 = 0.0;
		for l51 in 0..2 {
			self.fRec52[l51 as usize] = 0.0;
		}
		self.fTempPerm116 = 0.0;
		self.fTempPerm117 = 0.0;
		for l52 in 0..2 {
			self.fRec53[l52 as usize] = 0.0;
		}
		for l53 in 0..2 {
			self.fRec54[l53 as usize] = 0.0;
		}
		for l54 in 0..2 {
			self.fRec55[l54 as usize] = 0.0;
		}
		for l55 in 0..2 {
			self.fRec56[l55 as usize] = 0.0;
		}
		for l56 in 0..2 {
			self.fRec57[l56 as usize] = 0.0;
		}
		for l57 in 0..2 {
			self.fRec58[l57 as usize] = 0.0;
		}
		self.fTempPerm118 = 0.0;
		for l58 in 0..2 {
			self.fVec2[l58 as usize] = 0.0;
		}
		for l59 in 0..2 {
			self.fRec64[l59 as usize] = 0.0;
		}
		for l60 in 0..2 {
			self.fVec3[l60 as usize] = 0.0;
		}
		for l61 in 0..2 {
			self.fRec63[l61 as usize] = 0.0;
		}
		for l62 in 0..2 {
			self.fVec4[l62 as usize] = 0.0;
		}
		self.fTempPerm119 = 0.0;
		for l63 in 0..2 {
			self.fRec65[l63 as usize] = 0.0;
		}
		self.fTempPerm120 = 0.0;
		self.fTempPerm121 = 0.0;
		self.fTempPerm122 = 0.0;
		self.fTempPerm123 = 0.0;
		self.fTempPerm124 = 0.0;
		self.fTempPerm125 = 0.0;
		self.fTempPerm126 = 0.0;
		self.fTempPerm127 = 0.0;
		self.fTempPerm128 = 0.0;
		for l64 in 0..2 {
			self.fVec5[l64 as usize] = 0.0;
		}
		for l65 in 0..2 {
			self.fRec62[l65 as usize] = 0.0;
		}
		for l66 in 0..2 {
			self.fVec6[l66 as usize] = 0.0;
		}
		for l67 in 0..2 {
			self.fRec61[l67 as usize] = 0.0;
		}
		for l68 in 0..2 {
			self.fRec60[l68 as usize] = 0.0;
		}
		for l69 in 0..2 {
			self.fVec7[l69 as usize] = 0.0;
		}
		for l70 in 0..2 {
			self.fRec66[l70 as usize] = 0.0;
		}
		for l71 in 0..2 {
			self.fRec67[l71 as usize] = 0.0;
		}
		for l72 in 0..2 {
			self.fRec68[l72 as usize] = 0.0;
		}
		self.IOTA0 = 0;
		for l73 in 0..2 {
			self.fVec8[l73 as usize] = 0.0;
		}
		for l74 in 0..2 {
			self.fRec74[l74 as usize] = 0.0;
		}
		for l75 in 0..2 {
			self.fRec73[l75 as usize] = 0.0;
		}
		for l76 in 0..2 {
			self.fRec72[l76 as usize] = 0.0;
		}
		for l77 in 0..2 {
			self.fRec71[l77 as usize] = 0.0;
		}
		for l78 in 0..2 {
			self.fRec70[l78 as usize] = 0.0;
		}
		for l79 in 0..8192 {
			self.fRec69[l79 as usize] = 0.0;
		}
		self.fTempPerm129 = 0.0;
		self.fTempPerm130 = 0.0;
		self.fTempPerm131 = 0.0;
		self.fTempPerm132 = 0.0;
		self.fTempPerm133 = 0.0;
		self.fTempPerm134 = 0.0;
		self.fTempPerm135 = 0.0;
		self.fTempPerm136 = 0.0;
		self.fTempPerm137 = 0.0;
		self.fTempPerm138 = 0.0;
		self.fTempPerm139 = 0.0;
		self.fTempPerm140 = 0.0;
		self.fTempPerm141 = 0.0;
		self.fTempPerm142 = 0.0;
		self.fTempPerm143 = 0.0;
		self.fTempPerm144 = 0.0;
		self.fTempPerm145 = 0.0;
		self.fTempPerm146 = 0.0;
		self.fTempPerm147 = 0.0;
		self.fTempPerm148 = 0.0;
		self.fTempPerm149 = 0.0;
		self.fTempPerm150 = 0.0;
		self.fTempPerm151 = 0.0;
		self.fTempPerm152 = 0.0;
		self.fTempPerm153 = 0.0;
		self.fTempPerm154 = 0.0;
		self.fTempPerm155 = 0.0;
		self.fTempPerm156 = 0.0;
		self.fTempPerm157 = 0.0;
		self.fTempPerm158 = 0.0;
		self.fTempPerm159 = 0.0;
		for l80 in 0..2 {
			self.fRec75[l80 as usize] = 0.0;
		}
		self.fTempPerm160 = 0.0;
		self.fTempPerm161 = 0.0;
		self.fTempPerm162 = 0.0;
		for l81 in 0..2 {
			self.fRec76[l81 as usize] = 0.0;
		}
		self.fTempPerm163 = 0.0;
		self.fTempPerm164 = 0.0;
		self.fTempPerm165 = 0.0;
		for l82 in 0..2 {
			self.fRec77[l82 as usize] = 0.0;
		}
		self.fTempPerm166 = 0.0;
		self.fTempPerm167 = 0.0;
		for l83 in 0..2 {
			self.fRec78[l83 as usize] = 0.0;
		}
		for l84 in 0..2 {
			self.fRec79[l84 as usize] = 0.0;
		}
		for l85 in 0..2 {
			self.fRec80[l85 as usize] = 0.0;
		}
		for l86 in 0..2 {
			self.fRec81[l86 as usize] = 0.0;
		}
		for l87 in 0..2 {
			self.fRec82[l87 as usize] = 0.0;
		}
		for l88 in 0..2 {
			self.fRec83[l88 as usize] = 0.0;
		}
		self.fTempPerm168 = 0.0;
		self.fTempPerm169 = 0.0;
		self.fTempPerm170 = 0.0;
		self.fTempPerm171 = 0.0;
		self.fTempPerm172 = 0.0;
		self.fTempPerm173 = 0.0;
		self.fTempPerm174 = 0.0;
		self.fTempPerm175 = 0.0;
		self.fTempPerm176 = 0.0;
		self.fTempPerm177 = 0.0;
		self.fTempPerm178 = 0.0;
		self.fTempPerm179 = 0.0;
		self.fTempPerm180 = 0.0;
		self.fTempPerm181 = 0.0;
		self.fTempPerm182 = 0.0;
		self.fTempPerm183 = 0.0;
		self.fTempPerm184 = 0.0;
		self.fTempPerm185 = 0.0;
		self.fTempPerm186 = 0.0;
		self.fTempPerm187 = 0.0;
		self.fTempPerm188 = 0.0;
		self.fTempPerm189 = 0.0;
		self.fTempPerm190 = 0.0;
		self.fTempPerm191 = 0.0;
		self.fTempPerm192 = 0.0;
		self.fTempPerm193 = 0.0;
		self.fTempPerm194 = 0.0;
		self.fTempPerm195 = 0.0;
		self.fTempPerm196 = 0.0;
		self.fTempPerm197 = 0.0;
		self.fTempPerm198 = 0.0;
		for l89 in 0..2 {
			self.fRec85[l89 as usize] = 0.0;
		}
		self.fTempPerm199 = 0.0;
		self.fTempPerm200 = 0.0;
		self.fTempPerm201 = 0.0;
		for l90 in 0..2 {
			self.fRec86[l90 as usize] = 0.0;
		}
		self.fTempPerm202 = 0.0;
		self.fTempPerm203 = 0.0;
		for l91 in 0..2 {
			self.fRec87[l91 as usize] = 0.0;
		}
		self.fTempPerm204 = 0.0;
		self.fTempPerm205 = 0.0;
		for l92 in 0..2 {
			self.fRec88[l92 as usize] = 0.0;
		}
		for l93 in 0..2 {
			self.fRec89[l93 as usize] = 0.0;
		}
		for l94 in 0..2 {
			self.fRec90[l94 as usize] = 0.0;
		}
		for l95 in 0..2 {
			self.fRec91[l95 as usize] = 0.0;
		}
		for l96 in 0..2 {
			self.fRec92[l96 as usize] = 0.0;
		}
		for l97 in 0..2 {
			self.fRec93[l97 as usize] = 0.0;
		}
		self.fTempPerm206 = 0.0;
		self.fTempPerm207 = 0.0;
		self.fTempPerm208 = 0.0;
		self.fTempPerm209 = 0.0;
		self.fTempPerm210 = 0.0;
		self.fTempPerm211 = 0.0;
		self.fTempPerm212 = 0.0;
		self.fTempPerm213 = 0.0;
		self.fTempPerm214 = 0.0;
		self.fTempPerm215 = 0.0;
		self.fTempPerm216 = 0.0;
		self.fTempPerm217 = 0.0;
		self.fTempPerm218 = 0.0;
		self.fTempPerm219 = 0.0;
		self.fTempPerm220 = 0.0;
		self.fTempPerm221 = 0.0;
		self.fTempPerm222 = 0.0;
		self.fTempPerm223 = 0.0;
		self.fTempPerm224 = 0.0;
		self.fTempPerm225 = 0.0;
		self.fTempPerm226 = 0.0;
		self.fTempPerm227 = 0.0;
		self.fTempPerm228 = 0.0;
		self.fTempPerm229 = 0.0;
		self.fTempPerm230 = 0.0;
		self.fTempPerm231 = 0.0;
		self.fTempPerm232 = 0.0;
		self.fTempPerm233 = 0.0;
		self.fTempPerm234 = 0.0;
		self.fTempPerm235 = 0.0;
		self.fTempPerm236 = 0.0;
		for l98 in 0..2 {
			self.fRec95[l98 as usize] = 0.0;
		}
		self.fTempPerm237 = 0.0;
		self.fTempPerm238 = 0.0;
		self.fTempPerm239 = 0.0;
		for l99 in 0..2 {
			self.fRec96[l99 as usize] = 0.0;
		}
		self.fTempPerm240 = 0.0;
		self.fTempPerm241 = 0.0;
		for l100 in 0..2 {
			self.fRec97[l100 as usize] = 0.0;
		}
		self.fTempPerm242 = 0.0;
		self.fTempPerm243 = 0.0;
		for l101 in 0..2 {
			self.fRec98[l101 as usize] = 0.0;
		}
		for l102 in 0..2 {
			self.fRec99[l102 as usize] = 0.0;
		}
		for l103 in 0..2 {
			self.fRec100[l103 as usize] = 0.0;
		}
		for l104 in 0..2 {
			self.fRec101[l104 as usize] = 0.0;
		}
		for l105 in 0..2 {
			self.fRec102[l105 as usize] = 0.0;
		}
		for l106 in 0..2 {
			self.fRec103[l106 as usize] = 0.0;
		}
		self.fTempPerm244 = 0.0;
		for l107 in 0..2 {
			self.fRec13[l107 as usize] = 0.0;
		}
		self.fTempPerm245 = 0.0;
		self.fTempPerm246 = 0.0;
		self.fTempPerm247 = 0.0;
		for l108 in 0..2 {
			self.fRec105[l108 as usize] = 0.0;
		}
		self.fTempPerm248 = 0.0;
	}
	fn instance_constants(&mut self, sample_rate: i32) {
		self.fSampleRate = sample_rate;
		self.fConst0 = F32::min(1.92e+05, F32::max(1.0, (self.fSampleRate) as F32));
		self.fConst1 = 1.0 - 44.1 / self.fConst0;
		self.fConst2 = 1.0 / self.fConst0;
		self.fConst3 = 0.9999 * self.fConst0;
		self.fConst4 = 2e+03 / self.fConst0;
		self.fConst5 = 0.45 * self.fConst0;
		self.fConst6 = 3.1415927 / self.fConst0;
		self.fConst7 = 2.0 * self.fConst0;
		self.fConst8 = F32::exp(-(25.0 / self.fConst0));
		let mut fConst9: F32 = 1.0 / F32::tan(21991.148 / self.fConst0);
		self.fConst10 = 1.0 - fConst9;
		self.fConst11 = 1.0 / (fConst9 + 1.0);
		self.fConst12 = 1.0 / F32::tan(31.415926 / self.fConst0);
		self.fConst13 = 1.0 - self.fConst12;
		self.fConst14 = 1.0 / (self.fConst12 + 1.0);
		self.fConst15 = 1.0 / F32::tan(15.707963 / self.fConst0);
		self.fConst16 = 1.0 - self.fConst15;
		self.fConst17 = 1.0 / (self.fConst15 + 1.0);
		self.fConst18 = 0.2 * self.fConst0;
		self.fConst19 = 6.2831855 / self.fConst0;
		self.fConst20 = 9.424778 / self.fConst0;
		self.fConst21 = 0.15915494 * self.fConst0;
		let mut fConst22: F32 = 1.0 / F32::tan(28274.334 / self.fConst0);
		self.fConst23 = 1.0 - fConst22;
		self.fConst24 = 1.0 / (fConst22 + 1.0);
		self.fConst25 = 1e+03 / self.fConst0;
		self.fConst26 = 1e+01 / self.fConst0;
	}
	fn instance_init(&mut self, sample_rate: i32) {
		self.instance_constants(sample_rate);
		self.instance_reset_params();
		self.instance_clear();
	}
	fn init(&mut self, sample_rate: i32) {
		FxDsp::class_init(sample_rate);
		self.instance_init(sample_rate);
	}
	
	fn build_user_interface(&self, ui_interface: &mut dyn UI<Self::T>) {
		Self::build_user_interface_static(ui_interface);
	}
	
	fn build_user_interface_static(ui_interface: &mut dyn UI<Self::T>) {
		ui_interface.open_vertical_box("ABDrumFX");
		ui_interface.declare(None, "10", "");
		ui_interface.open_horizontal_box("Compressor");
		ui_interface.declare(Some(ParamIndex(0)), "0", "");
		ui_interface.add_horizontal_slider("Threshold Mod", ParamIndex(0), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(1)), "0", "");
		ui_interface.declare(Some(ParamIndex(1)), "tooltip", "0 dB is off. 4:1, hard knee, auto makeup");
		ui_interface.declare(Some(ParamIndex(1)), "unit", "dB");
		ui_interface.add_horizontal_slider("Threshold", ParamIndex(1), 0.0, -4e+01, 0.0, 0.1);
		ui_interface.declare(Some(ParamIndex(2)), "1", "");
		ui_interface.declare(Some(ParamIndex(2)), "style", "menu{'Squash 0.3/50 ms':0;'Tight 1/80 ms':1;'Punch 3/120 ms':2;'Snap 10/200 ms':3;'Open 30/400 ms':4}");
		ui_interface.add_num_entry("Timing", ParamIndex(2), 2.0, 0.0, 4.0, 1.0);
		ui_interface.close_box();
		ui_interface.declare(None, "11", "");
		ui_interface.open_horizontal_box("Filter");
		ui_interface.declare(Some(ParamIndex(3)), "0", "");
		ui_interface.add_horizontal_slider("Cutoff Mod", ParamIndex(3), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(4)), "0", "");
		ui_interface.declare(Some(ParamIndex(4)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(4)), "tooltip", "The SH-101's filter (lowpass, or bandpass/highpass by Type). At the top (20 kHz) it's off");
		ui_interface.declare(Some(ParamIndex(4)), "unit", "Hz");
		ui_interface.add_horizontal_slider("Cutoff", ParamIndex(4), 2e+04, 2e+01, 2e+04, 0.1);
		ui_interface.declare(Some(ParamIndex(5)), "1", "");
		ui_interface.add_horizontal_slider("Resonance Mod", ParamIndex(5), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(6)), "1", "");
		ui_interface.declare(Some(ParamIndex(6)), "tooltip", "Up to the edge of oscillation: the top rings for about 2 s, then dies away");
		ui_interface.add_horizontal_slider("Resonance", ParamIndex(6), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(7)), "2", "");
		ui_interface.declare(Some(ParamIndex(7)), "style", "menu{'Post (after Comb)':0;'Pre (into Drive)':1}");
		ui_interface.add_num_entry("Position", ParamIndex(7), 0.0, 0.0, 1.0, 1.0);
		ui_interface.declare(Some(ParamIndex(8)), "3", "");
		ui_interface.declare(Some(ParamIndex(8)), "style", "menu{'LP (24 dB)':0;'BP (12 dB each side)':1;'HP (24 dB)':2;'Gap (HP into LP)':3}");
		ui_interface.add_num_entry("Type", ParamIndex(8), 0.0, 0.0, 3.0, 1.0);
		ui_interface.declare(Some(ParamIndex(9)), "4", "");
		ui_interface.add_horizontal_slider("Width Mod", ParamIndex(9), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(10)), "4", "");
		ui_interface.declare(Some(ParamIndex(10)), "tooltip", "Gap only: how far above the cutoff the lowpass sits, 0 to 6 octaves");
		ui_interface.add_horizontal_slider("Width", ParamIndex(10), 0.33, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "12", "");
		ui_interface.open_horizontal_box("Chop");
		ui_interface.declare(Some(ParamIndex(11)), "0", "");
		ui_interface.add_horizontal_slider("Hold Mod", ParamIndex(11), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(12)), "0", "");
		ui_interface.declare(Some(ParamIndex(12)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(12)), "tooltip", "Each hit, then the gate slams shut. At the top (2 s) it's off");
		ui_interface.declare(Some(ParamIndex(12)), "unit", "ms");
		ui_interface.add_horizontal_slider("Hold", ParamIndex(12), 2e+03, 5.0, 2e+03, 0.1);
		ui_interface.declare(Some(ParamIndex(13)), "1", "");
		ui_interface.add_horizontal_slider("Rate Mod", ParamIndex(13), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(14)), "1", "");
		ui_interface.declare(Some(ParamIndex(14)), "tooltip", "Square-wave AM from each hit: its first fifth deepens it at 10 Hz, then 10 to 400 Hz");
		ui_interface.add_horizontal_slider("Rate", ParamIndex(14), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "6", "");
		ui_interface.open_horizontal_box("Crush");
		ui_interface.declare(Some(ParamIndex(15)), "0", "");
		ui_interface.add_horizontal_slider("Amount Mod", ParamIndex(15), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(16)), "0", "");
		ui_interface.declare(Some(ParamIndex(16)), "tooltip", "Lowers the sample rate (to 2 kHz), then the bit depth (to 4)");
		ui_interface.add_horizontal_slider("Amount", ParamIndex(16), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "7", "");
		ui_interface.open_horizontal_box("Drive");
		ui_interface.declare(Some(ParamIndex(17)), "0", "");
		ui_interface.declare(Some(ParamIndex(17)), "style", "menu{'Tape':0;'Tube':1;'Clip':2;'Fuzz':3}");
		ui_interface.add_num_entry("Type", ParamIndex(17), 0.0, 0.0, 3.0, 1.0);
		ui_interface.declare(Some(ParamIndex(18)), "1", "");
		ui_interface.add_horizontal_slider("Amount Mod", ParamIndex(18), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(19)), "1", "");
		ui_interface.declare(Some(ParamIndex(19)), "tooltip", "First third: blends the drive under the clean hit. Above: all drive, harder");
		ui_interface.add_horizontal_slider("Amount", ParamIndex(19), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "8", "");
		ui_interface.open_horizontal_box("Ring Mod");
		ui_interface.declare(Some(ParamIndex(20)), "0", "");
		ui_interface.add_horizontal_slider("Amount Mod", ParamIndex(20), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(21)), "0", "");
		ui_interface.declare(Some(ParamIndex(21)), "tooltip", "Deepens the ring mod as its carrier climbs from 1.07x to 3.7x Tone's pitch");
		ui_interface.add_horizontal_slider("Amount", ParamIndex(21), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "9", "");
		ui_interface.open_horizontal_box("Comb");
		ui_interface.declare(Some(ParamIndex(22)), "0", "");
		ui_interface.add_horizontal_slider("Amount Mod", ParamIndex(22), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(23)), "0", "");
		ui_interface.declare(Some(ParamIndex(23)), "tooltip", "Feedback (ring length) and mix together. Tuned to Tone's pitch, inharmonic");
		ui_interface.add_horizontal_slider("Amount", ParamIndex(23), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.add_horizontal_slider("env_attack", ParamIndex(24), 0.0, 0.0, 1e+03, 0.1);
		ui_interface.add_horizontal_slider("env_curve", ParamIndex(25), 0.5, 0.0, 1.0, 0.001);
		ui_interface.add_horizontal_slider("env_decay", ParamIndex(26), 3e+02, 5.0, 4e+03, 0.1);
		ui_interface.add_horizontal_slider("env_velocity", ParamIndex(27), 0.5, 0.0, 1.0, 0.001);
		ui_interface.add_button("hit", ParamIndex(28));
		ui_interface.add_horizontal_slider("tune", ParamIndex(29), 5e+01, 1.0, 2e+04, 0.01);
		ui_interface.add_horizontal_slider("vel", ParamIndex(30), 1.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
	}
	
	fn get_param(&self, param: ParamIndex) -> Option<Self::T> {
		match param.0 {
			28 => Some(self.fButton0),
			8 => Some(self.fEntry0),
			7 => Some(self.fEntry1),
			17 => Some(self.fEntry2),
			2 => Some(self.fEntry3),
			13 => Some(self.fHslider0),
			14 => Some(self.fHslider1),
			1 => Some(self.fHslider10),
			3 => Some(self.fHslider11),
			4 => Some(self.fHslider12),
			22 => Some(self.fHslider13),
			23 => Some(self.fHslider14),
			20 => Some(self.fHslider15),
			21 => Some(self.fHslider16),
			18 => Some(self.fHslider17),
			19 => Some(self.fHslider18),
			15 => Some(self.fHslider19),
			26 => Some(self.fHslider2),
			16 => Some(self.fHslider20),
			9 => Some(self.fHslider21),
			10 => Some(self.fHslider22),
			5 => Some(self.fHslider23),
			6 => Some(self.fHslider24),
			29 => Some(self.fHslider25),
			24 => Some(self.fHslider3),
			25 => Some(self.fHslider4),
			30 => Some(self.fHslider5),
			27 => Some(self.fHslider6),
			11 => Some(self.fHslider7),
			12 => Some(self.fHslider8),
			0 => Some(self.fHslider9),
			_ => None,
		}
	}
	
	fn set_param(&mut self, param: ParamIndex, value: Self::T) {
		match param.0 {
			28 => { self.fButton0 = value }
			8 => { self.fEntry0 = value }
			7 => { self.fEntry1 = value }
			17 => { self.fEntry2 = value }
			2 => { self.fEntry3 = value }
			13 => { self.fHslider0 = value }
			14 => { self.fHslider1 = value }
			1 => { self.fHslider10 = value }
			3 => { self.fHslider11 = value }
			4 => { self.fHslider12 = value }
			22 => { self.fHslider13 = value }
			23 => { self.fHslider14 = value }
			20 => { self.fHslider15 = value }
			21 => { self.fHslider16 = value }
			18 => { self.fHslider17 = value }
			19 => { self.fHslider18 = value }
			15 => { self.fHslider19 = value }
			26 => { self.fHslider2 = value }
			16 => { self.fHslider20 = value }
			9 => { self.fHslider21 = value }
			10 => { self.fHslider22 = value }
			5 => { self.fHslider23 = value }
			6 => { self.fHslider24 = value }
			29 => { self.fHslider25 = value }
			24 => { self.fHslider3 = value }
			25 => { self.fHslider4 = value }
			30 => { self.fHslider5 = value }
			27 => { self.fHslider6 = value }
			11 => { self.fHslider7 = value }
			12 => { self.fHslider8 = value }
			0 => { self.fHslider9 = value }
			_ => {}
		}
	}
	
	fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut[&mut[Self::T]]) {
		let (inputs0) = if let [inputs0, ..] = inputs {
			let inputs0 = inputs0[..count as usize].iter();
			(inputs0)
		} else {
			panic!("wrong number of inputs");
		};
		let (outputs0) = if let [outputs0, ..] = outputs {
			let outputs0 = outputs0[..count as usize].iter_mut();
			(outputs0)
		} else {
			panic!("wrong number of outputs");
		};
		let mut fSlow0: F32 = self.fButton0;
		let mut fSlow1: F32 = self.fHslider0;
		let mut fSlow2: F32 = self.fHslider1;
		let mut fSlow3: F32 = 0.001 * self.fHslider2;
		let mut fSlow4: F32 = 0.001 * self.fHslider3;
		let mut fSlow5: F32 = self.fHslider4;
		let mut fSlow6: F32 = self.fHslider5;
		let mut fSlow7: F32 = self.fHslider6;
		let mut fSlow8: F32 = self.fHslider7;
		let mut fSlow9: F32 = self.fHslider8;
		let mut fSlow10: F32 = self.fHslider9;
		let mut fSlow11: F32 = self.fHslider10;
		let mut fSlow12: F32 = self.fEntry0;
		let mut iSlow13: i32 = (fSlow12 > 2.5) as i32;
		let mut iSlow14: i32 = (self.fEntry1 > 0.5) as i32;
		let mut iSlow15: i32 = i32::wrapping_sub(1, iSlow14);
		let mut fSlow16: F32 = self.fHslider11;
		let mut fSlow17: F32 = self.fHslider12;
		let mut fSlow18: F32 = self.fHslider13;
		let mut fSlow19: F32 = self.fHslider14;
		let mut fSlow20: F32 = self.fHslider15;
		let mut fSlow21: F32 = self.fHslider16;
		let mut fSlow22: F32 = self.fHslider17;
		let mut fSlow23: F32 = self.fHslider18;
		let mut fSlow24: F32 = self.fHslider19;
		let mut fSlow25: F32 = self.fHslider20;
		let mut fTemp37: F32 = self.fTempPerm0;
		let mut fTemp38: F32 = self.fTempPerm1;
		let mut fTemp39: F32 = self.fTempPerm2;
		let mut fTemp40: F32 = self.fTempPerm3;
		let mut fTemp41: F32 = self.fTempPerm4;
		let mut fTemp42: F32 = self.fTempPerm5;
		let mut fTemp43: F32 = self.fTempPerm6;
		let mut fTemp44: F32 = self.fTempPerm7;
		let mut fTemp45: F32 = self.fTempPerm8;
		let mut fTemp46: F32 = self.fTempPerm9;
		let mut fTemp47: F32 = self.fTempPerm10;
		let mut fTemp48: F32 = self.fTempPerm11;
		let mut fTemp49: F32 = self.fTempPerm12;
		let mut fTemp50: F32 = self.fTempPerm13;
		let mut fTemp51: F32 = self.fTempPerm14;
		let mut fTemp52: F32 = self.fTempPerm15;
		let mut fTemp53: F32 = self.fTempPerm16;
		let mut fTemp54: F32 = self.fTempPerm17;
		let mut fTemp55: F32 = self.fTempPerm18;
		let mut fTemp56: F32 = self.fTempPerm19;
		let mut fTemp57: F32 = self.fTempPerm20;
		let mut fSlow26: F32 = self.fHslider21;
		let mut fSlow27: F32 = self.fHslider22;
		let mut fSlow28: F32 = self.fHslider23;
		let mut fSlow29: F32 = self.fHslider24;
		let mut fTemp68: F32 = self.fTempPerm21;
		let mut fTemp69: F32 = self.fTempPerm22;
		let mut fTemp70: F32 = self.fTempPerm23;
		let mut fTemp71: F32 = self.fTempPerm24;
		let mut fTemp72: F32 = self.fTempPerm25;
		let mut fTemp73: F32 = self.fTempPerm26;
		let mut fTemp74: F32 = self.fTempPerm27;
		let mut fTemp75: F32 = self.fTempPerm28;
		let mut fTemp76: F32 = self.fTempPerm29;
		let mut fTemp77: F32 = self.fTempPerm30;
		let mut fTemp78: F32 = self.fTempPerm31;
		let mut fTemp79: F32 = self.fTempPerm32;
		let mut fTemp80: F32 = self.fTempPerm33;
		let mut fTemp81: F32 = self.fTempPerm34;
		let mut fTemp82: F32 = self.fTempPerm35;
		let mut fTemp83: F32 = self.fTempPerm36;
		let mut fTemp84: F32 = self.fTempPerm37;
		let mut fTemp85: F32 = self.fTempPerm38;
		let mut fTemp86: F32 = self.fTempPerm39;
		let mut fTemp87: F32 = self.fTempPerm40;
		let mut fSlow30: F32 = ((fSlow12 == 2.0) as i32) as u32 as F32;
		let mut fSlow31: F32 = 4.0 * ((fSlow12 == 1.0) as i32) as u32 as F32;
		let mut fSlow32: F32 = ((fSlow12 == 0.0) as i32) as u32 as F32;
		let mut fTemp88: F32 = self.fTempPerm41;
		let mut fTemp91: F32 = self.fTempPerm42;
		let mut fTemp92: F32 = self.fTempPerm43;
		let mut fTemp93: F32 = self.fTempPerm44;
		let mut fTemp94: F32 = self.fTempPerm45;
		let mut fTemp95: F32 = self.fTempPerm46;
		let mut fTemp96: F32 = self.fTempPerm47;
		let mut fTemp97: F32 = self.fTempPerm48;
		let mut fTemp98: F32 = self.fTempPerm49;
		let mut fTemp99: F32 = self.fTempPerm50;
		let mut fTemp100: F32 = self.fTempPerm51;
		let mut fTemp101: F32 = self.fTempPerm52;
		let mut fTemp102: F32 = self.fTempPerm53;
		let mut fTemp103: F32 = self.fTempPerm54;
		let mut fTemp104: F32 = self.fTempPerm55;
		let mut fTemp105: F32 = self.fTempPerm56;
		let mut fTemp106: F32 = self.fTempPerm57;
		let mut fTemp107: F32 = self.fTempPerm58;
		let mut fTemp108: F32 = self.fTempPerm59;
		let mut fTemp109: F32 = self.fTempPerm60;
		let mut fTemp110: F32 = self.fTempPerm61;
		let mut fTemp111: F32 = self.fTempPerm62;
		let mut fTemp112: F32 = self.fTempPerm63;
		let mut fTemp113: F32 = self.fTempPerm64;
		let mut fTemp114: F32 = self.fTempPerm65;
		let mut fTemp115: F32 = self.fTempPerm66;
		let mut fTemp116: F32 = self.fTempPerm67;
		let mut fTemp117: F32 = self.fTempPerm68;
		let mut fTemp118: F32 = self.fTempPerm69;
		let mut fTemp119: F32 = self.fTempPerm70;
		let mut fTemp120: F32 = self.fTempPerm71;
		let mut fTemp121: F32 = self.fTempPerm72;
		let mut fTemp122: F32 = self.fTempPerm73;
		let mut fTemp123: F32 = self.fTempPerm74;
		let mut fTemp124: F32 = self.fTempPerm75;
		let mut fTemp125: F32 = self.fTempPerm76;
		let mut fTemp126: F32 = self.fTempPerm77;
		let mut fTemp127: F32 = self.fTempPerm78;
		let mut fTemp128: F32 = self.fTempPerm79;
		let mut fTemp131: F32 = self.fTempPerm80;
		let mut fTemp132: F32 = self.fTempPerm81;
		let mut fTemp133: F32 = self.fTempPerm82;
		let mut fTemp134: F32 = self.fTempPerm83;
		let mut fTemp135: F32 = self.fTempPerm84;
		let mut fTemp136: F32 = self.fTempPerm85;
		let mut fTemp137: F32 = self.fTempPerm86;
		let mut fTemp138: F32 = self.fTempPerm87;
		let mut fTemp139: F32 = self.fTempPerm88;
		let mut fTemp140: F32 = self.fTempPerm89;
		let mut fTemp141: F32 = self.fTempPerm90;
		let mut fTemp142: F32 = self.fTempPerm91;
		let mut fTemp143: F32 = self.fTempPerm92;
		let mut fTemp144: F32 = self.fTempPerm93;
		let mut fTemp145: F32 = self.fTempPerm94;
		let mut fTemp146: F32 = self.fTempPerm95;
		let mut fTemp147: F32 = self.fTempPerm96;
		let mut fTemp148: F32 = self.fTempPerm97;
		let mut fTemp149: F32 = self.fTempPerm98;
		let mut fTemp150: F32 = self.fTempPerm99;
		let mut fTemp151: F32 = self.fTempPerm100;
		let mut fTemp152: F32 = self.fTempPerm101;
		let mut fTemp153: F32 = self.fTempPerm102;
		let mut fTemp154: F32 = self.fTempPerm103;
		let mut fTemp155: F32 = self.fTempPerm104;
		let mut fTemp156: F32 = self.fTempPerm105;
		let mut fTemp157: F32 = self.fTempPerm106;
		let mut fTemp158: F32 = self.fTempPerm107;
		let mut fTemp159: F32 = self.fTempPerm108;
		let mut fTemp160: F32 = self.fTempPerm109;
		let mut fTemp161: F32 = self.fTempPerm110;
		let mut fTemp162: F32 = self.fTempPerm111;
		let mut fTemp163: F32 = self.fTempPerm112;
		let mut fTemp164: F32 = self.fTempPerm113;
		let mut fTemp165: F32 = self.fTempPerm114;
		let mut fTemp166: F32 = self.fTempPerm115;
		let mut fTemp167: F32 = self.fTempPerm116;
		let mut fTemp168: F32 = self.fTempPerm117;
		let mut fTemp169: F32 = self.fTempPerm118;
		let mut fSlow33: F32 = (iSlow13) as F32;
		let mut fSlow34: F32 = self.fEntry2;
		let mut iSlow35: i32 = (fSlow34 == 1.0) as i32;
		let mut iSlow36: i32 = (fSlow34 == 3.0) as i32;
		let mut iSlow37: i32 = (fSlow34 >= 2.0) as i32;
		let mut iSlow38: i32 = (fSlow34 >= 1.0) as i32;
		let mut iSlow39: i32 = if iSlow37 != 0 {0} else {if iSlow38 != 0 {0} else {6}};
		let mut fSlow40: F32 = F32::sqrt(F32::powf(1e+01, 0.05 * (-iSlow39) as F32));
		let mut fSlow41: F32 = 942.4778 / fSlow40;
		let mut fSlow42: F32 = self.fConst7 + fSlow41;
		let mut iSlow43: i32 = (fSlow34 >= 3.0) as i32;
		let mut fSlow44: F32 = F32::powf(1e+01, 0.05 * (if iSlow37 != 0 {if iSlow43 != 0 {0} else {6}} else {0}) as F32);
		let mut fSlow45: F32 = 942.4778 * fSlow40;
		let mut fSlow46: F32 = self.fConst7 + fSlow45;
		let mut fSlow47: F32 = F32::sqrt(fSlow44);
		let mut fSlow48: F32 = 18849.557 / fSlow47;
		let mut fSlow49: F32 = self.fConst7 + fSlow48;
		let mut fSlow50: F32 = fSlow48 - self.fConst7;
		let mut fSlow51: F32 = F32::min(fSlow34, 2.0);
		let mut iSlow52: i32 = (fSlow51 >= 2.0) as i32;
		let mut iSlow53: i32 = (fSlow51 >= 1.0) as i32;
		let mut iSlow54: i32 = if iSlow37 != 0 {15} else {if iSlow38 != 0 {12} else {9}};
		let mut fSlow55: F32 = (i32::wrapping_sub(if iSlow37 != 0 {if iSlow43 != 0 {36} else {40}} else {if iSlow38 != 0 {30} else {24}}, iSlow54)) as F32;
		let mut fSlow56: F32 = (iSlow54) as F32;
		let mut fSlow57: F32 = ((fSlow34 == 0.0) as i32) as u32 as F32;
		let mut fSlow58: F32 = 0.12 * fSlow57;
		let mut fSlow59: F32 = 18849.557 * fSlow47;
		let mut fSlow60: F32 = self.fConst7 + fSlow59;
		let mut fSlow61: F32 = F32::sqrt(F32::powf(1e+01, 0.05 * (iSlow39) as F32));
		let mut fSlow62: F32 = 942.4778 / fSlow61;
		let mut fSlow63: F32 = self.fConst7 + fSlow62;
		let mut fSlow64: F32 = 942.4778 * fSlow61;
		let mut fSlow65: F32 = fSlow64 - self.fConst7;
		let mut fSlow66: F32 = self.fConst7 + fSlow64;
		let mut fSlow67: F32 = fSlow62 - self.fConst7;
		let mut fSlow68: F32 = fSlow59 - self.fConst7;
		let mut fTemp227: F32 = self.fTempPerm119;
		let mut fTemp228: F32 = self.fTempPerm120;
		let mut fTemp229: F32 = self.fTempPerm121;
		let mut fTemp230: F32 = self.fTempPerm122;
		let mut fTemp231: F32 = self.fTempPerm123;
		let mut fTemp232: F32 = self.fTempPerm124;
		let mut fTemp233: F32 = self.fTempPerm125;
		let mut fTemp234: F32 = self.fTempPerm126;
		let mut fTemp235: F32 = self.fTempPerm127;
		let mut fTemp236: F32 = self.fTempPerm128;
		let mut fSlow69: F32 = fSlow45 - self.fConst7;
		let mut fSlow70: F32 = fSlow41 - self.fConst7;
		let mut fSlow71: F32 = self.fHslider25;
		let mut fSlow72: F32 = 1.07 * fSlow71;
		let mut fSlow73: F32 = F32::max(2e+01, F32::min(self.fConst18, fSlow71));
		let mut fSlow74: F32 = F32::atan(0.00011111111 * fSlow73);
		let mut fSlow75: F32 = self.fConst19 * fSlow73;
		let mut fSlow76: F32 = self.fConst20 * fSlow73;
		let mut fSlow77: F32 = F32::max(-0.9999, F32::min(-0.0001, -((1.0 - fSlow76) / (fSlow76 + 1.0))));
		let mut fSlow78: F32 = 4.0 * (fSlow75 - 2.0 * F32::atan2(fSlow77 * F32::sin(fSlow75), fSlow77 * F32::cos(fSlow75) + 1.0));
		let mut iSlow79: i32 = (F32::max(1.0, F32::min(4094.0, self.fConst21 * ((6.2831855 - (fSlow78 + fSlow74)) / fSlow73) + -1.0))) as i32;
		let mut iSlow80: i32 = i32::wrapping_add(std::cmp::min(4097, std::cmp::max(0, i32::wrapping_add(iSlow79, 1))), 1);
		let mut fSlow81: F32 = F32::max(1.0, F32::min(4094.0, self.fConst21 * ((6.2831855 - fSlow78 - fSlow74) / fSlow73) + -1.0));
		let mut fSlow82: F32 = F32::floor(fSlow81);
		let mut fSlow83: F32 = fSlow81 - fSlow82;
		let mut iSlow84: i32 = i32::wrapping_add(std::cmp::min(4097, std::cmp::max(0, iSlow79)), 1);
		let mut fSlow85: F32 = fSlow82 + (1.0 - fSlow81);
		let mut fTemp255: F32 = self.fTempPerm129;
		let mut fTemp256: F32 = self.fTempPerm130;
		let mut fTemp257: F32 = self.fTempPerm131;
		let mut fTemp258: F32 = self.fTempPerm132;
		let mut fTemp259: F32 = self.fTempPerm133;
		let mut fTemp260: F32 = self.fTempPerm134;
		let mut fTemp261: F32 = self.fTempPerm135;
		let mut fTemp262: F32 = self.fTempPerm136;
		let mut fTemp263: F32 = self.fTempPerm137;
		let mut fTemp264: F32 = self.fTempPerm138;
		let mut fTemp265: F32 = self.fTempPerm139;
		let mut fTemp266: F32 = self.fTempPerm140;
		let mut fTemp267: F32 = self.fTempPerm141;
		let mut fTemp268: F32 = self.fTempPerm142;
		let mut fTemp269: F32 = self.fTempPerm143;
		let mut fTemp270: F32 = self.fTempPerm144;
		let mut fTemp271: F32 = self.fTempPerm145;
		let mut fTemp272: F32 = self.fTempPerm146;
		let mut fTemp273: F32 = self.fTempPerm147;
		let mut fTemp274: F32 = self.fTempPerm148;
		let mut fTemp275: F32 = self.fTempPerm149;
		let mut fTemp276: F32 = self.fTempPerm150;
		let mut fTemp277: F32 = self.fTempPerm151;
		let mut fTemp278: F32 = self.fTempPerm152;
		let mut fTemp279: F32 = self.fTempPerm153;
		let mut fTemp280: F32 = self.fTempPerm154;
		let mut fTemp281: F32 = self.fTempPerm155;
		let mut fTemp282: F32 = self.fTempPerm156;
		let mut fTemp283: F32 = self.fTempPerm157;
		let mut fTemp284: F32 = self.fTempPerm158;
		let mut fTemp285: F32 = self.fTempPerm159;
		let mut fTemp286: F32 = self.fTempPerm160;
		let mut fTemp287: F32 = self.fTempPerm161;
		let mut fTemp288: F32 = self.fTempPerm162;
		let mut fTemp289: F32 = self.fTempPerm163;
		let mut fTemp290: F32 = self.fTempPerm164;
		let mut fTemp291: F32 = self.fTempPerm165;
		let mut fTemp292: F32 = self.fTempPerm166;
		let mut fTemp293: F32 = self.fTempPerm167;
		let mut fTemp294: F32 = self.fTempPerm168;
		let mut fTemp300: F32 = self.fTempPerm169;
		let mut fTemp301: F32 = self.fTempPerm170;
		let mut fTemp302: F32 = self.fTempPerm171;
		let mut fTemp303: F32 = self.fTempPerm172;
		let mut fTemp304: F32 = self.fTempPerm173;
		let mut fTemp305: F32 = self.fTempPerm174;
		let mut fTemp306: F32 = self.fTempPerm175;
		let mut fTemp307: F32 = self.fTempPerm176;
		let mut fTemp308: F32 = self.fTempPerm177;
		let mut fTemp309: F32 = self.fTempPerm178;
		let mut fTemp310: F32 = self.fTempPerm179;
		let mut fTemp311: F32 = self.fTempPerm180;
		let mut fTemp312: F32 = self.fTempPerm181;
		let mut fTemp313: F32 = self.fTempPerm182;
		let mut fTemp314: F32 = self.fTempPerm183;
		let mut fTemp315: F32 = self.fTempPerm184;
		let mut fTemp316: F32 = self.fTempPerm185;
		let mut fTemp317: F32 = self.fTempPerm186;
		let mut fTemp318: F32 = self.fTempPerm187;
		let mut fTemp319: F32 = self.fTempPerm188;
		let mut fTemp320: F32 = self.fTempPerm189;
		let mut fTemp321: F32 = self.fTempPerm190;
		let mut fTemp322: F32 = self.fTempPerm191;
		let mut fTemp323: F32 = self.fTempPerm192;
		let mut fTemp324: F32 = self.fTempPerm193;
		let mut fTemp325: F32 = self.fTempPerm194;
		let mut fTemp326: F32 = self.fTempPerm195;
		let mut fTemp327: F32 = self.fTempPerm196;
		let mut fTemp328: F32 = self.fTempPerm197;
		let mut fTemp329: F32 = self.fTempPerm198;
		let mut fTemp330: F32 = self.fTempPerm199;
		let mut fTemp331: F32 = self.fTempPerm200;
		let mut fTemp332: F32 = self.fTempPerm201;
		let mut fTemp333: F32 = self.fTempPerm202;
		let mut fTemp334: F32 = self.fTempPerm203;
		let mut fTemp335: F32 = self.fTempPerm204;
		let mut fTemp336: F32 = self.fTempPerm205;
		let mut fTemp337: F32 = self.fTempPerm206;
		let mut fTemp341: F32 = self.fTempPerm207;
		let mut fTemp342: F32 = self.fTempPerm208;
		let mut fTemp343: F32 = self.fTempPerm209;
		let mut fTemp344: F32 = self.fTempPerm210;
		let mut fTemp345: F32 = self.fTempPerm211;
		let mut fTemp346: F32 = self.fTempPerm212;
		let mut fTemp347: F32 = self.fTempPerm213;
		let mut fTemp348: F32 = self.fTempPerm214;
		let mut fTemp349: F32 = self.fTempPerm215;
		let mut fTemp350: F32 = self.fTempPerm216;
		let mut fTemp351: F32 = self.fTempPerm217;
		let mut fTemp352: F32 = self.fTempPerm218;
		let mut fTemp353: F32 = self.fTempPerm219;
		let mut fTemp354: F32 = self.fTempPerm220;
		let mut fTemp355: F32 = self.fTempPerm221;
		let mut fTemp356: F32 = self.fTempPerm222;
		let mut fTemp357: F32 = self.fTempPerm223;
		let mut fTemp358: F32 = self.fTempPerm224;
		let mut fTemp359: F32 = self.fTempPerm225;
		let mut fTemp360: F32 = self.fTempPerm226;
		let mut fTemp361: F32 = self.fTempPerm227;
		let mut fTemp362: F32 = self.fTempPerm228;
		let mut fTemp363: F32 = self.fTempPerm229;
		let mut fTemp364: F32 = self.fTempPerm230;
		let mut fTemp365: F32 = self.fTempPerm231;
		let mut fTemp366: F32 = self.fTempPerm232;
		let mut fTemp367: F32 = self.fTempPerm233;
		let mut fTemp368: F32 = self.fTempPerm234;
		let mut fTemp369: F32 = self.fTempPerm235;
		let mut fTemp370: F32 = self.fTempPerm236;
		let mut fTemp371: F32 = self.fTempPerm237;
		let mut fTemp372: F32 = self.fTempPerm238;
		let mut fTemp373: F32 = self.fTempPerm239;
		let mut fTemp374: F32 = self.fTempPerm240;
		let mut fTemp375: F32 = self.fTempPerm241;
		let mut fTemp376: F32 = self.fTempPerm242;
		let mut fTemp377: F32 = self.fTempPerm243;
		let mut fTemp378: F32 = self.fTempPerm244;
		let mut iSlow86: i32 = (self.fEntry3) as i32;
		let mut iSlow87: i32 = (iSlow86 >= 3) as i32;
		let mut iSlow88: i32 = (iSlow86 >= 2) as i32;
		let mut iSlow89: i32 = (iSlow86 >= 1) as i32;
		let mut iSlow90: i32 = (iSlow86 >= 4) as i32;
		let mut fSlow91: F32 = F32::exp(-(self.fConst25 / (if iSlow87 != 0 {if iSlow90 != 0 {400} else {200}} else {if iSlow88 != 0 {120} else {if iSlow89 != 0 {80} else {50}}}) as F32));
		let mut fSlow92: F32 = F32::exp(-(self.fConst25 / if iSlow87 != 0 {(if iSlow90 != 0 {30} else {10}) as F32} else {if iSlow88 != 0 {3.0} else {if iSlow89 != 0 {1.0} else {0.3}}}));
		let mut fTemp389: F32 = self.fTempPerm245;
		let mut fTemp390: F32 = self.fTempPerm246;
		let mut fTemp391: F32 = self.fTempPerm247;
		let mut fTemp392: F32 = self.fTempPerm248;
		let zipped_iterators = inputs0.zip(outputs0);
		for (input0, output0) in zipped_iterators {
			let mut fRec35: F32 = 0.0;
			let mut fRec49: F32 = 0.0;
			let mut fRec59: F32 = 0.0;
			let mut fRec84: F32 = 0.0;
			let mut fRec94: F32 = 0.0;
			let mut fRec104: F32 = 0.0;
			self.iVec0[0] = 1;
			self.fVec1[0] = fSlow0;
			let mut iTemp0: i32 = (fSlow0 > self.fVec1[1]) as i32;
			let mut iTemp1: i32 = i32::wrapping_sub(1, iTemp0);
			let mut fTemp2: F32 = (iTemp1) as F32;
			let mut fTemp3: F32 = 1.0 - self.fConst1 * fTemp2;
			self.fRec0[0] = fSlow1 * fTemp3 + self.fConst1 * fTemp2 * self.fRec0[1];
			self.fRec1[0] = fSlow2 * fTemp3 + self.fConst1 * fTemp2 * self.fRec1[1];
			self.fRec2[0] = fSlow3 * fTemp3 + self.fConst1 * fTemp2 * self.fRec2[1];
			self.fRec3[0] = fSlow4 * fTemp3 + self.fConst1 * fTemp2 * self.fRec3[1];
			self.iRec4[0] = i32::wrapping_mul(iTemp1, i32::wrapping_add(self.iRec4[1], 1));
			let mut fTemp4: F32 = (self.iRec4[0]) as F32;
			let mut fTemp5: F32 = self.fConst2 * fTemp4;
			self.fRec5[0] = fSlow5 * fTemp3 + self.fConst1 * fTemp2 * self.fRec5[1];
			let mut fTemp6: F32 = F32::powf(1.0 - F32::max(0.0, F32::min(1.0, (fTemp5 - self.fRec3[0]) / F32::max(0.0001, self.fRec2[0]))), 6.0 * self.fRec5[0] + 1.0);
			let mut fTemp7: F32 = F32::min(1.0, self.fConst2 * (fTemp4 / F32::max(1e-05, self.fRec3[0])));
			self.fRec6[0] = if iTemp0 != 0 {fSlow6} else {self.fRec6[1]};
			self.fRec7[0] = fSlow7 * fTemp3 + self.fConst1 * fTemp2 * self.fRec7[1];
			let mut fTemp8: F32 = 1.0 - self.fRec7[0] * (1.0 - self.fRec6[0]);
			self.iRec8[0] = std::cmp::max(self.iRec8[1], iTemp0);
			let mut fTemp9: F32 = (self.iRec8[0]) as F32;
			let mut fTemp10: F32 = if (self.fRec0[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec1[0] + self.fRec0[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))} else {self.fRec1[0]};
			let mut iTemp11: i32 = (fTemp10 > 0.0001) as i32;
			self.fRec9[0] = fSlow8 * fTemp3 + self.fConst1 * fTemp2 * self.fRec9[1];
			self.fRec10[0] = fSlow9 * fTemp3 + self.fConst1 * fTemp2 * self.fRec10[1];
			let mut fTemp12: F32 = if (self.fRec9[0] != 0.0) as i32 != 0 {1995.0 * FxDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.0005012531 * (self.fRec10[0] + -5.0)))) + self.fRec9[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))) + 5.0} else {self.fRec10[0]};
			let mut iTemp13: i32 = (fTemp12 < 1999.0) as i32;
			let mut iTemp14: i32 = iTemp13 | iTemp11;
			self.fRec11[0] = fSlow10 * fTemp3 + self.fConst1 * fTemp2 * self.fRec11[1];
			let mut iTemp15: i32 = (self.fRec11[0] != 0.0) as i32;
			self.fRec12[0] = fSlow11 * fTemp3 + self.fConst1 * fTemp2 * self.fRec12[1];
			let mut fTemp16: F32 = 1.0 - F32::max(0.0, F32::min(1.0, 0.025 * (self.fRec12[0] + 4e+01) + self.fRec11[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6));
			self.fRec14[0] = fSlow16 * fTemp3 + self.fConst1 * fTemp2 * self.fRec14[1];
			self.fRec15[0] = fSlow17 * fTemp3 + self.fConst1 * fTemp2 * self.fRec15[1];
			let mut fTemp17: F32 = if (self.fRec14[0] != 0.0) as i32 != 0 {1.998e+04 * FxDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 5.005005e-05 * (self.fRec15[0] + -2e+01)))) + self.fRec14[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))) + 2e+01} else {self.fRec15[0]};
			let mut fTemp18: F32 = if iSlow15 != 0 {fTemp17} else {2e+04};
			let mut fTemp19: F32 = if iSlow13 != 0 {2e+04} else {fTemp18};
			let mut iTemp20: i32 = (fTemp19 >= 19999.0) as i32;
			self.fRec16[0] = fSlow18 * fTemp3 + self.fConst1 * fTemp2 * self.fRec16[1];
			self.fRec17[0] = fSlow19 * fTemp3 + self.fConst1 * fTemp2 * self.fRec17[1];
			let mut fTemp21: F32 = F32::max(0.0, F32::min(1.0, if (self.fRec16[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec17[0] + self.fRec16[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))} else {self.fRec17[0]}));
			let mut iTemp22: i32 = (fTemp21 > 0.0) as i32;
			self.fRec18[0] = fSlow20 * fTemp3 + self.fConst1 * fTemp2 * self.fRec18[1];
			self.fRec19[0] = fSlow21 * fTemp3 + self.fConst1 * fTemp2 * self.fRec19[1];
			let mut fTemp23: F32 = F32::max(0.0, F32::min(1.0, if (self.fRec18[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec19[0] + self.fRec18[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))} else {self.fRec19[0]}));
			let mut iTemp24: i32 = (fTemp23 > 0.0) as i32;
			self.fRec20[0] = fSlow22 * fTemp3 + self.fConst1 * fTemp2 * self.fRec20[1];
			self.fRec21[0] = fSlow23 * fTemp3 + self.fConst1 * fTemp2 * self.fRec21[1];
			let mut fTemp25: F32 = F32::max(0.0, F32::min(1.0, if (self.fRec20[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec21[0] + self.fRec20[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))} else {self.fRec21[0]}));
			let mut iTemp26: i32 = (fTemp25 > 0.0) as i32;
			let mut fTemp27: F32 = if iSlow14 != 0 {fTemp17} else {2e+04};
			let mut fTemp28: F32 = if iSlow13 != 0 {2e+04} else {fTemp27};
			self.fRec22[0] = fSlow24 * fTemp3 + self.fConst1 * fTemp2 * self.fRec22[1];
			self.fRec23[0] = fSlow25 * fTemp3 + self.fConst1 * fTemp2 * self.fRec23[1];
			let mut fTemp29: F32 = F32::max(0.0, F32::min(1.0, if (self.fRec22[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec23[0] + self.fRec22[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))} else {self.fRec23[0]}));
			let mut fTemp30: F32 = *input0;
			let mut fTemp31: F32 = F32::exp(0.6931472 * (F32::max(1.0, F32::min(16.0, 16.0 - 12.0 * F32::max(0.0, F32::min(1.0, 1.6666666 * (fTemp29 + -0.4))))) + -1.0));
			let mut fTemp32: F32 = self.fConst0 * F32::powf(self.fConst4, F32::max(0.0, F32::min(1.0, 1.6666666 * fTemp29)));
			let mut fTemp33: F32 = if i32::wrapping_sub(1, self.iVec0[1]) != 0 {0.0} else {self.fRec25[1] + self.fConst2 * F32::max(fTemp32, 0.0)};
			self.fRec25[0] = fTemp33 - F32::floor(fTemp33);
			self.fRec24[0] = if ((self.fRec25[0] < self.fRec25[1]) as i32) | ((fTemp32 >= self.fConst3) as i32) != 0 {fTemp30} else {self.fRec24[1]};
			let mut fTemp34: F32 = if (fTemp29 > 0.0001) as i32 != 0 {F32::floor(self.fRec24[0] * fTemp31 + 0.5) / fTemp31} else {fTemp30};
			let mut fTemp35: F32 = F32::max(0.0, F32::min(1.0, 0.00025006253 * (fTemp28 + -1.6e+04)));
			let mut fTemp36: F32 = ((fTemp28 < 19999.0) as i32) as u32 as F32;
			if (fTemp36 != 0.0) as i32 != 0 {
				fTemp37 = F32::abs(0.5 * self.fRec30[1]);
				fTemp38 = ((fTemp37 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp37)) + ((fTemp37 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp37) / F32::max(fTemp37, 0.001);
				fTemp39 = F32::max(1e+01, F32::min(self.fConst5, fTemp28));
				fTemp40 = F32::tan(self.fConst6 * fTemp39);
				fTemp41 = fTemp40 * fTemp38;
				fTemp42 = fTemp41 + 1.0;
				fTemp43 = F32::abs(0.5 * self.fRec33[1]);
				fTemp44 = ((fTemp43 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp43)) + ((fTemp43 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp43) / F32::max(fTemp43, 0.001);
				fTemp45 = fTemp40 * fTemp44;
				fTemp46 = fTemp45 + 1.0;
				fTemp47 = F32::abs(0.5 * self.fRec32[1]);
				fTemp48 = ((fTemp47 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp47)) + ((fTemp47 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp47) / F32::max(fTemp47, 0.001);
				fTemp49 = fTemp40 * fTemp48;
				fTemp50 = fTemp49 + 1.0;
				fTemp51 = F32::abs(0.5 * self.fRec31[1]);
				fTemp52 = ((fTemp51 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp51)) + ((fTemp51 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp51) / F32::max(fTemp51, 0.001);
				fTemp53 = fTemp40 * fTemp52;
				fTemp54 = fTemp53 + 1.0;
				fTemp55 = fTemp42 * fTemp54 * fTemp50;
				fTemp56 = F32::abs(self.fRec34[1]);
				fTemp57 = ((fTemp56 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp56)) + ((fTemp56 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp56) / F32::max(fTemp56, 0.001);
			}
				let mut fTemp58: F32 = if iSlow13 != 0 {fTemp27} else {2e+04};
				let mut fTemp59: F32 = ((fTemp58 < 19999.0) as i32) as u32 as F32;
				self.fRec37[0] = fSlow26 * fTemp3 + self.fConst1 * fTemp2 * self.fRec37[1];
				self.fRec38[0] = fSlow27 * fTemp3 + self.fConst1 * fTemp2 * self.fRec38[1];
				let mut fTemp60: F32 = F32::exp(4.158883 * F32::max(0.0, F32::min(1.0, if (self.fRec37[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec38[0] + self.fRec37[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))} else {self.fRec38[0]})));
				let mut fTemp61: F32 = if iSlow13 & ((fTemp27 < 19999.0) as i32) != 0 {F32::min(2e+04, fTemp27 * fTemp60)} else {2e+04};
				let mut fTemp62: F32 = ((fTemp61 < 19999.0) as i32) as u32 as F32;
				let mut fTemp63: F32 = ((fTemp19 < 19999.0) as i32) as u32 as F32;
				let mut fTemp64: F32 = if iSlow13 & ((fTemp18 < 19999.0) as i32) != 0 {F32::min(2e+04, fTemp18 * fTemp60)} else {2e+04};
				let mut fTemp65: F32 = ((fTemp64 < 19999.0) as i32) as u32 as F32;
				let mut fTemp66: F32 = if iSlow13 != 0 {fTemp18} else {2e+04};
				let mut fTemp67: F32 = ((fTemp66 < 19999.0) as i32) as u32 as F32;
				if ((fTemp67 != 0.0) as i32) | (((fTemp65 != 0.0) as i32) | (((fTemp63 != 0.0) as i32) | (((fTemp36 != 0.0) as i32) | (((fTemp62 != 0.0) as i32) | ((fTemp59 != 0.0) as i32))))) != 0 {
					self.fRec36[0] = fSlow28 * fTemp3 + self.fConst1 * fTemp2 * self.fRec36[1];
					self.fRec39[0] = fSlow29 * fTemp3 + self.fConst1 * fTemp2 * self.fRec39[1];
					fTemp68 = if (self.fRec36[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec39[0] + self.fRec36[0] * fTemp9 * fTemp8 * fTemp7 * fTemp6))} else {self.fRec39[0]};
				}
					if ((fTemp67 != 0.0) as i32) | (((fTemp63 != 0.0) as i32) | (((fTemp36 != 0.0) as i32) | ((fTemp59 != 0.0) as i32))) != 0 {
						fTemp69 = F32::powf(F32::max(0.0, F32::min(1.0, fTemp68)), 1.5);
					}
						if (fTemp36 != 0.0) as i32 != 0 {
							fTemp70 = FxDsp_faustpower4_f(1.0 - F32::powf(F32::min(0.5, 0.54970527 / fTemp39), fTemp69));
							fTemp71 = FxDsp_faustpower4_f(fTemp40) * fTemp38;
							fTemp72 = fTemp46 * (4.0 * (fTemp71 * fTemp70 * fTemp57 * fTemp52 * fTemp48 * fTemp44 / (fTemp55 * fTemp46)) + 1.0);
							fTemp73 = self.fRec29[1] + fTemp45 * (self.fRec28[1] + fTemp49 * (self.fRec27[1] + fTemp53 * self.fRec26[1] / fTemp42) / fTemp54) / fTemp50 + fTemp71 * fTemp34 * fTemp52 * fTemp48 * fTemp44 / fTemp55;
							fTemp74 = fTemp70 * fTemp57;
							fTemp75 = fTemp74 * fTemp73 / fTemp72;
							fTemp76 = 4.0 * fTemp75;
							fTemp77 = self.fRec26[1] + fTemp41 * (fTemp34 - fTemp76);
							fTemp78 = fTemp77 / fTemp42;
							fTemp79 = 2.0 * fTemp78 - self.fRec26[1];
							self.fRec26[0] = if (F32::abs(fTemp79) > 1e+06) as i32 != 0 {0.0} else {fTemp79};
							fTemp80 = self.fRec27[1] + fTemp53 * fTemp77 / fTemp42;
							fTemp81 = fTemp80 / fTemp54;
							fTemp82 = 2.0 * fTemp81 - self.fRec27[1];
							self.fRec27[0] = if (F32::abs(fTemp82) > 1e+06) as i32 != 0 {0.0} else {fTemp82};
							fTemp83 = (self.fRec28[1] + fTemp49 * fTemp80 / fTemp54) / fTemp50;
							fTemp84 = 2.0 * fTemp83;
							fTemp85 = fTemp84 - self.fRec28[1];
							self.fRec28[0] = if (F32::abs(fTemp85) > 1e+06) as i32 != 0 {0.0} else {fTemp85};
							fTemp86 = fTemp73 / fTemp72;
							fTemp87 = 2.0 * fTemp86 - self.fRec29[1];
							self.fRec29[0] = if (F32::abs(fTemp87) > 1e+06) as i32 != 0 {0.0} else {fTemp87};
							self.fRec30[0] = fTemp34 - (fTemp76 + fTemp78);
							self.fRec31[0] = fTemp78 - fTemp81;
							self.fRec32[0] = fTemp81 - fTemp83;
							self.fRec33[0] = fTemp83 - fTemp86;
							self.fRec34[0] = fTemp86;
							fRec35 = fSlow32 * (fTemp73 * (2.0 * fTemp74 + 1.0) / fTemp72) + fSlow31 * (fTemp86 + fTemp81 - fTemp84) + fSlow30 * (6.0 * fTemp81 + fTemp34 + fTemp86 - 4.0 * (fTemp83 + fTemp75 + fTemp78));
							fTemp88 = if (F32::abs(fRec35) > 1e+06) as i32 != 0 {0.0} else {fRec35} * fTemp36;
						}
							let mut fTemp89: F32 = if (fTemp28 >= 19999.0) as i32 != 0 {fTemp34} else {(1.0 - fTemp35) * fTemp36 * fTemp88 + fTemp35 * fTemp34};
							let mut fTemp90: F32 = F32::max(0.0, F32::min(1.0, 0.00025006253 * (fTemp58 + -1.6e+04)));
							if (fTemp59 != 0.0) as i32 != 0 {
								fTemp91 = F32::abs(0.5 * self.fRec44[1]);
								fTemp92 = ((fTemp91 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp91)) + ((fTemp91 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp91) / F32::max(fTemp91, 0.001);
								fTemp93 = F32::max(1e+01, F32::min(self.fConst5, fTemp58));
								fTemp94 = F32::tan(self.fConst6 * fTemp93);
								fTemp95 = fTemp94 * fTemp92;
								fTemp96 = fTemp95 + 1.0;
								fTemp97 = F32::abs(0.5 * self.fRec47[1]);
								fTemp98 = ((fTemp97 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp97)) + ((fTemp97 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp97) / F32::max(fTemp97, 0.001);
								fTemp99 = fTemp94 * fTemp98;
								fTemp100 = fTemp99 + 1.0;
								fTemp101 = F32::abs(0.5 * self.fRec46[1]);
								fTemp102 = ((fTemp101 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp101)) + ((fTemp101 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp101) / F32::max(fTemp101, 0.001);
								fTemp103 = fTemp94 * fTemp102;
								fTemp104 = fTemp103 + 1.0;
								fTemp105 = F32::abs(0.5 * self.fRec45[1]);
								fTemp106 = ((fTemp105 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp105)) + ((fTemp105 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp105) / F32::max(fTemp105, 0.001);
								fTemp107 = fTemp94 * fTemp106;
								fTemp108 = fTemp107 + 1.0;
								fTemp109 = fTemp96 * fTemp108 * fTemp104;
								fTemp110 = F32::abs(self.fRec48[1]);
								fTemp111 = ((fTemp110 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp110)) + ((fTemp110 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp110) / F32::max(fTemp110, 0.001);
								fTemp112 = FxDsp_faustpower4_f(1.0 - F32::powf(F32::min(0.5, 0.54970527 / fTemp93), fTemp69));
								fTemp113 = FxDsp_faustpower4_f(fTemp94);
								fTemp114 = fTemp100 * (4.0 * (fTemp113 * fTemp92 * fTemp112 * fTemp111 * fTemp106 * fTemp102 * fTemp98 / (fTemp109 * fTemp100)) + 1.0);
								fTemp115 = self.fRec43[1] + fTemp99 * (self.fRec42[1] + fTemp103 * (self.fRec41[1] + fTemp107 * self.fRec40[1] / fTemp96) / fTemp108) / fTemp104 + fTemp34 * fTemp113 * fTemp92 * fTemp106 * fTemp102 * fTemp98 / fTemp109;
								fTemp116 = fTemp112 * fTemp111 * fTemp115 / fTemp114;
								fTemp117 = 4.0 * fTemp116;
								fTemp118 = self.fRec40[1] + fTemp95 * (fTemp34 - fTemp117);
								fTemp119 = fTemp118 / fTemp96;
								fTemp120 = 2.0 * fTemp119 - self.fRec40[1];
								self.fRec40[0] = if (F32::abs(fTemp120) > 1e+06) as i32 != 0 {0.0} else {fTemp120};
								fTemp121 = self.fRec41[1] + fTemp107 * fTemp118 / fTemp96;
								fTemp122 = fTemp121 / fTemp108;
								fTemp123 = 2.0 * fTemp122 - self.fRec41[1];
								self.fRec41[0] = if (F32::abs(fTemp123) > 1e+06) as i32 != 0 {0.0} else {fTemp123};
								fTemp124 = (self.fRec42[1] + fTemp103 * fTemp121 / fTemp108) / fTemp104;
								fTemp125 = 2.0 * fTemp124 - self.fRec42[1];
								self.fRec42[0] = if (F32::abs(fTemp125) > 1e+06) as i32 != 0 {0.0} else {fTemp125};
								fTemp126 = fTemp115 / fTemp114;
								fTemp127 = 2.0 * fTemp126 - self.fRec43[1];
								self.fRec43[0] = if (F32::abs(fTemp127) > 1e+06) as i32 != 0 {0.0} else {fTemp127};
								self.fRec44[0] = fTemp34 - (fTemp117 + fTemp119);
								self.fRec45[0] = fTemp119 - fTemp122;
								self.fRec46[0] = fTemp122 - fTemp124;
								self.fRec47[0] = fTemp124 - fTemp126;
								self.fRec48[0] = fTemp126;
								fRec49 = 6.0 * fTemp122 + fTemp34 + fTemp126 - 4.0 * (fTemp124 + fTemp116 + fTemp119);
								fTemp128 = if (F32::abs(fRec49) > 1e+06) as i32 != 0 {0.0} else {fRec49} * fTemp59;
							}
								let mut fTemp129: F32 = if (fTemp58 >= 19999.0) as i32 != 0 {fTemp34} else {(1.0 - fTemp90) * fTemp59 * fTemp128 + fTemp34 * fTemp90};
								let mut fTemp130: F32 = F32::max(0.0, F32::min(1.0, 0.00025006253 * (fTemp61 + -1.6e+04)));
								if (fTemp62 != 0.0) as i32 != 0 {
									fTemp131 = F32::abs(0.5 * self.fRec54[1]);
									fTemp132 = ((fTemp131 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp131)) + ((fTemp131 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp131) / F32::max(fTemp131, 0.001);
									fTemp133 = F32::max(1e+01, F32::min(self.fConst5, fTemp61));
									fTemp134 = F32::tan(self.fConst6 * fTemp133);
									fTemp135 = fTemp134 * fTemp132;
									fTemp136 = fTemp135 + 1.0;
									fTemp137 = F32::abs(0.5 * self.fRec57[1]);
									fTemp138 = ((fTemp137 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp137)) + ((fTemp137 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp137) / F32::max(fTemp137, 0.001);
									fTemp139 = fTemp134 * fTemp138;
									fTemp140 = fTemp139 + 1.0;
									fTemp141 = F32::abs(0.5 * self.fRec56[1]);
									fTemp142 = ((fTemp141 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp141)) + ((fTemp141 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp141) / F32::max(fTemp141, 0.001);
									fTemp143 = fTemp134 * fTemp142;
									fTemp144 = fTemp143 + 1.0;
									fTemp145 = F32::abs(0.5 * self.fRec55[1]);
									fTemp146 = ((fTemp145 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp145)) + ((fTemp145 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp145) / F32::max(fTemp145, 0.001);
									fTemp147 = fTemp134 * fTemp146;
									fTemp148 = fTemp147 + 1.0;
									fTemp149 = fTemp136 * fTemp148 * fTemp144;
									fTemp150 = F32::abs(self.fRec58[1]);
									fTemp151 = ((fTemp150 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp150)) + ((fTemp150 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp150) / F32::max(fTemp150, 0.001);
								}
									if ((fTemp65 != 0.0) as i32) | ((fTemp62 != 0.0) as i32) != 0 {
										fTemp152 = F32::powf(F32::max(0.0, F32::min(1.0, 0.7 * fTemp68)), 1.5);
									}
										if (fTemp62 != 0.0) as i32 != 0 {
											fTemp153 = FxDsp_faustpower4_f(1.0 - F32::powf(F32::min(0.5, 0.54970527 / fTemp133), fTemp152));
											fTemp154 = FxDsp_faustpower4_f(fTemp134) * fTemp132;
											fTemp155 = fTemp140 * (4.0 * (fTemp154 * fTemp153 * fTemp151 * fTemp146 * fTemp142 * fTemp138 / (fTemp149 * fTemp140)) + 1.0);
											fTemp156 = self.fRec53[1] + fTemp139 * (self.fRec52[1] + fTemp143 * (self.fRec51[1] + fTemp147 * self.fRec50[1] / fTemp136) / fTemp148) / fTemp144 + fTemp154 * fTemp129 * fTemp146 * fTemp142 * fTemp138 / fTemp149;
											fTemp157 = fTemp153 * fTemp151;
											fTemp158 = 4.0 * (fTemp157 * fTemp156 / fTemp155);
											fTemp159 = self.fRec50[1] + fTemp135 * (fTemp129 - fTemp158);
											fTemp160 = fTemp159 / fTemp136;
											fTemp161 = 2.0 * fTemp160 - self.fRec50[1];
											self.fRec50[0] = if (F32::abs(fTemp161) > 1e+06) as i32 != 0 {0.0} else {fTemp161};
											fTemp162 = self.fRec51[1] + fTemp147 * fTemp159 / fTemp136;
											fTemp163 = fTemp162 / fTemp148;
											fTemp164 = 2.0 * fTemp163 - self.fRec51[1];
											self.fRec51[0] = if (F32::abs(fTemp164) > 1e+06) as i32 != 0 {0.0} else {fTemp164};
											fTemp165 = (self.fRec52[1] + fTemp143 * fTemp162 / fTemp148) / fTemp144;
											fTemp166 = 2.0 * fTemp165 - self.fRec52[1];
											self.fRec52[0] = if (F32::abs(fTemp166) > 1e+06) as i32 != 0 {0.0} else {fTemp166};
											fTemp167 = fTemp156 / fTemp155;
											fTemp168 = 2.0 * fTemp167 - self.fRec53[1];
											self.fRec53[0] = if (F32::abs(fTemp168) > 1e+06) as i32 != 0 {0.0} else {fTemp168};
											self.fRec54[0] = fTemp129 - (fTemp158 + fTemp160);
											self.fRec55[0] = fTemp160 - fTemp163;
											self.fRec56[0] = fTemp163 - fTemp165;
											self.fRec57[0] = fTemp165 - fTemp167;
											self.fRec58[0] = fTemp167;
											fRec59 = fTemp156 * (2.0 * fTemp157 + 1.0) / fTemp155;
											fTemp169 = if (F32::abs(fRec59) > 1e+06) as i32 != 0 {0.0} else {fRec59} * fTemp62;
										}
											let mut fTemp170: F32 = fTemp89 + fSlow33 * (if (fTemp61 >= 19999.0) as i32 != 0 {fTemp129} else {(1.0 - fTemp130) * fTemp62 * fTemp169 + fTemp130 * fTemp129} - fTemp89);
											self.fVec2[0] = fTemp170;
											let mut fTemp171: F32 = fTemp25 + -0.33333334;
											let mut fTemp172: F32 = F32::max(0.0, F32::min(1.0, 1.5 * fTemp171));
											let mut fTemp173: F32 = F32::powf(1e+01, 0.05 * (fSlow56 + fSlow55 * F32::powf(fTemp172, 1.5)));
											let mut fTemp174: F32 = 0.8 * fTemp173;
											let mut fTemp175: F32 = F32::tanh(fTemp174);
											let mut fTemp176: F32 = 0.012 * fTemp173;
											let mut fTemp177: F32 = 0.5 * fTemp172;
											let mut fTemp178: F32 = 0.7 - fTemp177;
											let mut fTemp179: F32 = fTemp177 + 1.3;
											let mut fTemp180: F32 = if iSlow36 != 0 {F32::max(-1.0, F32::min(1.0, fTemp173 * (0.788 * fTemp179 * ((fTemp174 > fTemp176) as i32) as u32 as F32 + 0.812 * fTemp178 * ((fTemp174 < -fTemp176) as i32) as u32 as F32)))} else {if iSlow52 != 0 {F32::max(-1.0, F32::min(1.0, fTemp174))} else {if iSlow53 != 0 {fTemp175 * ((fTemp174 < 0.0) as i32) as u32 as F32 + (i32::wrapping_mul(2, (fTemp174 >= 0.0) as i32)) as F32 * F32::tanh(0.4 * fTemp173)} else {fTemp175}}};
											let mut fTemp181: F32 = F32::powf(1e+01, -(fSlow58 * fTemp172));
											self.fRec64[0] = -((self.fRec64[1] * fSlow67 - (fTemp170 * fSlow66 + self.fVec2[1] * fSlow65)) / fSlow63);
											let mut fTemp182: F32 = self.fRec64[0] * fSlow44;
											self.fVec3[0] = fTemp182;
											self.fRec63[0] = -((self.fRec63[1] * fSlow68 - (fTemp182 * fSlow49 + fSlow50 * self.fVec3[1])) / fSlow60);
											let mut fTemp183: F32 = self.fRec63[0] * fTemp173;
											self.fVec4[0] = fTemp183;
											let mut fTemp184: F32 = fTemp183 + self.fVec4[1];
											let mut fTemp185: F32 = 0.5 * fTemp184;
											let mut fTemp186: F32 = F32::tanh(fTemp185);
											let mut fTemp187: F32 = fTemp183 - self.fVec4[1];
											let mut fTemp188: F32 = F32::abs(fTemp187);
											let mut iTemp189: i32 = (fTemp188 > 0.0001) as i32;
											let mut fTemp190: F32 = (i32::wrapping_sub(1, iTemp189)) as F32;
											let mut fTemp191: F32 = F32::abs(self.fVec4[1]);
											let mut fTemp192: F32 = fTemp191 + F32::log(F32::exp(-(2.0 * fTemp191)) + 1.0, std::f32::consts::E);
											let mut fTemp193: F32 = F32::abs(fTemp183);
											let mut fTemp194: F32 = fTemp193 + F32::log(F32::exp(-(2.0 * fTemp193)) + 1.0, std::f32::consts::E);
											let mut fTemp195: F32 = fTemp183 * self.fVec4[1];
											let mut fTemp196: F32 = F32::max(fTemp193, fTemp191);
											let mut fTemp197: F32 = F32::exp(-(2.0 * fTemp196)) + 1.0;
											let mut fTemp198: F32 = F32::min(fTemp193, fTemp191);
											let mut fTemp199: F32 = fTemp198 - fTemp196;
											let mut fTemp200: F32 = 2.0 * fTemp199;
											let mut fTemp201: F32 = F32::abs(fTemp200);
											let mut fTemp202: F32 = F32::exp(-(2.0 * fTemp198)) * (2.0 * fTemp199 * ((fTemp201 < 0.001) as i32) as u32 as F32 * (fTemp199 * (0.6666667 * fTemp199 + 1.0) + 1.0) + ((fTemp201 >= 0.001) as i32) as u32 as F32 * (F32::exp(F32::max(fTemp200, -8e+01)) + -1.0));
											let mut fTemp203: F32 = fTemp202 / fTemp197;
											let mut fTemp204: F32 = F32::abs(-fTemp203);
											let mut fTemp205: F32 = fTemp193 + (i32::wrapping_add(i32::wrapping_mul(2, (fTemp193 <= fTemp191) as i32), -1)) as F32 * (((fTemp204 >= 0.001) as i32) as u32 as F32 * F32::log(1.0 - fTemp203, std::f32::consts::E) - fTemp202 * ((fTemp204 < 0.001) as i32) as u32 as F32 * (fTemp202 * (0.33333334 * fTemp203 + 0.5) / fTemp197 + 1.0) / fTemp197) - fTemp191;
											let mut fTemp206: F32 = F32::abs(0.5 * self.fVec4[1]);
											let mut iTemp207: i32 = (self.fVec4[1] >= 0.0) as i32;
											let mut iTemp208: i32 = (self.fVec4[1] < 0.0) as i32;
											let mut fTemp209: F32 = F32::abs(0.5 * fTemp183);
											let mut iTemp210: i32 = (fTemp183 >= 0.0) as i32;
											let mut iTemp211: i32 = (fTemp183 < 0.0) as i32;
											let mut iTemp212: i32 = i32::wrapping_mul(iTemp210, iTemp207);
											let mut iTemp213: i32 = i32::wrapping_mul(iTemp211, iTemp208);
											let mut fTemp214: F32 = F32::max(fTemp209, fTemp206);
											let mut fTemp215: F32 = F32::exp(-(2.0 * fTemp214)) + 1.0;
											let mut fTemp216: F32 = F32::min(fTemp209, fTemp206);
											let mut fTemp217: F32 = fTemp216 - fTemp214;
											let mut fTemp218: F32 = 2.0 * fTemp217;
											let mut fTemp219: F32 = F32::abs(fTemp218);
											let mut fTemp220: F32 = F32::exp(-(2.0 * fTemp216)) * (2.0 * fTemp217 * ((fTemp219 < 0.001) as i32) as u32 as F32 * (fTemp217 * (0.6666667 * fTemp217 + 1.0) + 1.0) + ((fTemp219 >= 0.001) as i32) as u32 as F32 * (F32::exp(F32::max(fTemp218, -8e+01)) + -1.0));
											let mut fTemp221: F32 = fTemp220 / fTemp215;
											let mut fTemp222: F32 = F32::abs(-fTemp221);
											let mut iTemp223: i32 = (fTemp191 <= 1.0) as i32;
											let mut iTemp224: i32 = (fTemp193 <= 1.0) as i32;
											let mut iTemp225: i32 = i32::wrapping_mul(iTemp224, iTemp223);
											let mut fTemp226: F32 = (i32::wrapping_mul(iSlow36, iTemp26)) as F32;
											if (fTemp226 != 0.0) as i32 != 0 {
												fTemp227 = 1.0 / fTemp178;
												self.fRec65[0] = F32::max(self.fConst8 * self.fRec65[1], F32::abs(fTemp170));
												fTemp228 = 0.05 * self.fRec65[0] + 0.012;
												fTemp229 = fTemp173 * fTemp228;
												fTemp230 = fTemp229 + fTemp227;
												fTemp231 = 1.0 / fTemp179;
												fTemp232 = fTemp229 + fTemp231;
												fTemp233 = self.fVec4[1] + fTemp229;
												fTemp234 = fTemp173 * (self.fRec63[0] + fTemp228);
												fTemp235 = fTemp173 * (self.fRec63[0] - fTemp228);
												fTemp236 = if (((i32::wrapping_sub(((fTemp183 > fTemp229) as i32) + ((fTemp183 > fTemp232) as i32), ((fTemp183 < -fTemp229) as i32) + ((fTemp183 < -fTemp230) as i32))) == (i32::wrapping_sub(((self.fVec4[1] > fTemp229) as i32) + ((self.fVec4[1] > fTemp232) as i32), ((self.fVec4[1] < -fTemp229) as i32) + ((self.fVec4[1] < -fTemp230) as i32)))) as i32) | ((fTemp188 < (0.001 * (fTemp193 + fTemp191 + 1.0))) as i32) != 0 {F32::max(-1.0, F32::min(1.0, fTemp179 * ((fTemp185 > fTemp229) as i32) as u32 as F32 * (fTemp185 - fTemp229) + fTemp178 * ((fTemp185 < -fTemp229) as i32) as u32 as F32 * (fTemp185 + fTemp229)))} else {(0.5 * (fTemp179 * FxDsp_faustpower2_f(F32::max(0.0, F32::min(fTemp231, fTemp235))) + fTemp178 * FxDsp_faustpower2_f(F32::max(0.0, F32::min(fTemp227, -fTemp234))) - (fTemp179 * FxDsp_faustpower2_f(F32::max(0.0, F32::min(fTemp231, self.fVec4[1] - fTemp229))) + fTemp178 * FxDsp_faustpower2_f(F32::max(0.0, F32::min(fTemp227, -fTemp233))))) + F32::max(0.0, fTemp235 - fTemp231) + F32::max(0.0, -(fTemp227 + fTemp234)) - (F32::max(0.0, self.fVec4[1] - fTemp232) + F32::max(0.0, -(fTemp227 + fTemp233)))) / (fTemp183 + ((fTemp187 == 0.0) as i32) as u32 as F32 - self.fVec4[1])} * fTemp226;
											}
												let mut fTemp237: F32 = if iSlow36 != 0 {fTemp236} else {(iTemp189) as F32 * if iSlow52 != 0 {0.5 * fTemp187 * (iTemp225) as F32 * fTemp184 + (i32::wrapping_sub(1, iTemp225)) as F32 * (((fTemp193 > 1.0) as i32) as u32 as F32 * (fTemp193 + -0.5) + 0.5 * (FxDsp_faustpower2_f(self.fRec63[0]) * FxDsp_faustpower2_f(fTemp173) * (iTemp224) as F32 - FxDsp_faustpower2_f(self.fVec4[1]) * (iTemp223) as F32) - ((fTemp191 > 1.0) as i32) as u32 as F32 * (fTemp191 + -0.5))} else {if iSlow53 != 0 {fTemp205 * (iTemp213) as F32 + (i32::wrapping_mul(4, iTemp212)) as F32 * (fTemp209 + (i32::wrapping_add(i32::wrapping_mul(2, (fTemp209 <= fTemp206) as i32), -1)) as F32 * (((fTemp222 >= 0.001) as i32) as u32 as F32 * F32::log(1.0 - fTemp221, std::f32::consts::E) - fTemp220 * ((fTemp222 < 0.001) as i32) as u32 as F32 * (fTemp220 * (0.33333334 * fTemp221 + 0.5) / fTemp215 + 1.0) / fTemp215) - fTemp206) + (i32::wrapping_sub(1, i32::wrapping_add(iTemp213, iTemp212))) as F32 * ((fTemp194 + -0.6931472) * (iTemp211) as F32 + (i32::wrapping_mul(4, iTemp210)) as F32 * (fTemp209 + F32::log(F32::exp(-(2.0 * fTemp209)) + 1.0, std::f32::consts::E) + -0.6931472) - ((fTemp192 + -0.6931472) * (iTemp208) as F32 + (i32::wrapping_mul(4, iTemp207)) as F32 * (fTemp206 + F32::log(F32::exp(-(2.0 * fTemp206)) + 1.0, std::f32::consts::E) + -0.6931472)))} else {((fTemp195 >= 0.0) as i32) as u32 as F32 * fTemp205 + ((fTemp195 < 0.0) as i32) as u32 as F32 * (fTemp194 - fTemp192)}} / (fTemp183 + fTemp190 - self.fVec4[1]) + fTemp190 * if iSlow52 != 0 {F32::max(-1.0, F32::min(1.0, fTemp185))} else {if iSlow53 != 0 {fTemp186 * ((fTemp185 < 0.0) as i32) as u32 as F32 + (i32::wrapping_mul(2, (fTemp185 >= 0.0) as i32)) as F32 * F32::tanh(0.25 * fTemp184)} else {fTemp186}}};
												let mut fTemp238: F32 = if (F32::abs(fTemp237) > 1e+06) as i32 != 0 {0.0} else {fTemp237};
												self.fVec5[0] = fTemp238 * fTemp181 / fTemp180;
												self.fRec62[0] = (0.8 * (fSlow68 * self.fVec5[1] + fSlow60 * fTemp238 * fTemp181 / fTemp180) - self.fRec62[1] * fSlow50) / fSlow49;
												self.fVec6[0] = self.fRec62[0] / fSlow44;
												self.fRec61[0] = -((self.fRec61[1] * fSlow70 - (self.fVec6[1] * fSlow69 + self.fRec62[0] * fSlow46 / fSlow44)) / fSlow42);
												self.fRec60[0] = -(self.fConst11 * (self.fConst10 * self.fRec60[1] - (self.fRec61[0] + self.fRec61[1])));
												let mut fTemp239: F32 = self.fRec61[0] * (1.0 - fSlow57 * fTemp172) + fSlow57 * self.fRec60[0] * fTemp172;
												self.fVec7[0] = fTemp239;
												let mut fTemp240: F32 = fTemp239 - self.fVec7[1];
												self.fRec66[0] = -(self.fConst14 * (self.fConst13 * self.fRec66[1] - self.fConst12 * fTemp240));
												self.fRec67[0] = -(self.fConst17 * (self.fConst16 * self.fRec67[1] - self.fConst15 * fTemp240));
												let mut fTemp241: F32 = if iSlow35 != 0 {self.fRec67[0]} else {if iSlow36 != 0 {self.fRec66[0]} else {fTemp239}};
												let mut fTemp242: F32 = F32::max(0.0, F32::min(1.0, 3.0 * fTemp25)) + F32::max(0.0, F32::min(1.0, 6.0 * fTemp171));
												let mut fTemp243: F32 = if iTemp26 != 0 {fTemp170 * (1.0 - 0.5 * fTemp242) + 0.5 * fTemp242 * if (F32::abs(fTemp241) > 1e+06) as i32 != 0 {0.0} else {fTemp241}} else {fTemp170};
												let mut fTemp244: F32 = F32::powf(fTemp23, 0.7);
												let mut fTemp245: F32 = self.fRec68[1] + self.fConst2 * F32::max(1.0, F32::min(self.fConst5, fSlow72 * F32::powf(3.457944, fTemp23)));
												self.fRec68[0] = if iTemp0 != 0 {0.0} else {fTemp245 - F32::floor(fTemp245)};
												let mut fTemp246: F32 = F32::sin(6.2831855 * self.fRec68[0]);
												let mut fTemp247: F32 = if iTemp24 != 0 {fTemp243 * (1.0 - fTemp244 + fTemp246 * fTemp244)} else {fTemp243};
												let mut fTemp248: F32 = F32::sqrt(fTemp21);
												let mut fTemp249: F32 = fSlow85 * self.fRec69[((i32::wrapping_sub(self.IOTA0, iSlow84)) & 8191) as usize] + fSlow83 * self.fRec69[((i32::wrapping_sub(self.IOTA0, iSlow80)) & 8191) as usize];
												self.fVec8[0] = fTemp249;
												self.fRec74[0] = self.fVec8[1] - fSlow77 * (self.fRec74[1] - fTemp249);
												self.fRec73[0] = self.fRec74[1] - fSlow77 * (self.fRec73[1] - self.fRec74[0]);
												self.fRec72[0] = self.fRec73[1] - fSlow77 * (self.fRec72[1] - self.fRec73[0]);
												self.fRec71[0] = self.fRec72[1] - fSlow77 * (self.fRec71[1] - self.fRec72[0]);
												self.fRec70[0] = -(self.fConst24 * (self.fConst23 * self.fRec70[1] - (self.fRec71[0] + self.fRec71[1])));
												self.fRec69[(self.IOTA0 & 8191) as usize] = 0.96 * self.fRec70[0] * fTemp248 + 2.0 * fTemp247 * (1.0 - 0.96 * fTemp248);
												let mut fTemp250: F32 = self.fRec69[(self.IOTA0 & 8191) as usize];
												let mut fTemp251: F32 = fTemp21 * if (F32::abs(fTemp250) > 1e+06) as i32 != 0 {0.0} else {fTemp250};
												let mut fTemp252: F32 = 1.0 - fTemp21;
												let mut fTemp253: F32 = if iTemp22 != 0 {fTemp247 * fTemp252 + fTemp251} else {fTemp247};
												let mut fTemp254: F32 = F32::max(0.0, F32::min(1.0, 0.00025006253 * (fTemp19 + -1.6e+04)));
												if (fTemp63 != 0.0) as i32 != 0 {
													fTemp255 = F32::abs(0.5 * self.fRec79[1]);
													fTemp256 = ((fTemp255 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp255)) + ((fTemp255 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp255) / F32::max(fTemp255, 0.001);
													fTemp257 = F32::max(1e+01, F32::min(self.fConst5, fTemp19));
													fTemp258 = F32::tan(self.fConst6 * fTemp257);
													fTemp259 = fTemp258 * fTemp256;
													fTemp260 = fTemp259 + 1.0;
													fTemp261 = F32::abs(0.5 * self.fRec82[1]);
													fTemp262 = ((fTemp261 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp261)) + ((fTemp261 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp261) / F32::max(fTemp261, 0.001);
													fTemp263 = fTemp258 * fTemp262;
													fTemp264 = fTemp263 + 1.0;
													fTemp265 = F32::abs(0.5 * self.fRec81[1]);
													fTemp266 = ((fTemp265 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp265)) + ((fTemp265 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp265) / F32::max(fTemp265, 0.001);
													fTemp267 = fTemp258 * fTemp266;
													fTemp268 = fTemp267 + 1.0;
													fTemp269 = F32::abs(0.5 * self.fRec80[1]);
													fTemp270 = ((fTemp269 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp269)) + ((fTemp269 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp269) / F32::max(fTemp269, 0.001);
													fTemp271 = fTemp258 * fTemp270;
													fTemp272 = fTemp271 + 1.0;
													fTemp273 = fTemp260 * fTemp272 * fTemp268;
													fTemp274 = F32::abs(self.fRec83[1]);
													fTemp275 = ((fTemp274 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp274)) + ((fTemp274 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp274) / F32::max(fTemp274, 0.001);
													fTemp276 = FxDsp_faustpower4_f(1.0 - F32::powf(F32::min(0.5, 0.54970527 / fTemp257), fTemp69));
													fTemp277 = FxDsp_faustpower4_f(fTemp258) * fTemp256;
													fTemp278 = fTemp264 * (4.0 * (fTemp277 * fTemp276 * fTemp275 * fTemp270 * fTemp266 * fTemp262 / (fTemp273 * fTemp264)) + 1.0);
													fTemp279 = self.fRec78[1] + fTemp263 * (self.fRec77[1] + fTemp267 * (self.fRec76[1] + fTemp271 * self.fRec75[1] / fTemp260) / fTemp272) / fTemp268 + fTemp277 * fTemp253 * fTemp270 * fTemp266 * fTemp262 / fTemp273;
													fTemp280 = fTemp276 * fTemp275;
													fTemp281 = fTemp280 * fTemp279 / fTemp278;
													fTemp282 = 4.0 * fTemp281;
													fTemp283 = self.fRec75[1] + fTemp259 * (fTemp253 - fTemp282);
													fTemp284 = fTemp283 / fTemp260;
													fTemp285 = 2.0 * fTemp284 - self.fRec75[1];
													self.fRec75[0] = if (F32::abs(fTemp285) > 1e+06) as i32 != 0 {0.0} else {fTemp285};
													fTemp286 = self.fRec76[1] + fTemp271 * fTemp283 / fTemp260;
													fTemp287 = fTemp286 / fTemp272;
													fTemp288 = 2.0 * fTemp287 - self.fRec76[1];
													self.fRec76[0] = if (F32::abs(fTemp288) > 1e+06) as i32 != 0 {0.0} else {fTemp288};
													fTemp289 = (self.fRec77[1] + fTemp267 * fTemp286 / fTemp272) / fTemp268;
													fTemp290 = 2.0 * fTemp289;
													fTemp291 = fTemp290 - self.fRec77[1];
													self.fRec77[0] = if (F32::abs(fTemp291) > 1e+06) as i32 != 0 {0.0} else {fTemp291};
													fTemp292 = fTemp279 / fTemp278;
													fTemp293 = 2.0 * fTemp292 - self.fRec78[1];
													self.fRec78[0] = if (F32::abs(fTemp293) > 1e+06) as i32 != 0 {0.0} else {fTemp293};
													self.fRec79[0] = fTemp253 - (fTemp282 + fTemp284);
													self.fRec80[0] = fTemp284 - fTemp287;
													self.fRec81[0] = fTemp287 - fTemp289;
													self.fRec82[0] = fTemp289 - fTemp292;
													self.fRec83[0] = fTemp292;
													fRec84 = fSlow32 * (fTemp279 * (2.0 * fTemp280 + 1.0) / fTemp278) + fSlow31 * (fTemp292 + fTemp287 - fTemp290) + fSlow30 * (6.0 * fTemp287 + fTemp253 + fTemp292 - 4.0 * (fTemp289 + fTemp281 + fTemp284));
													fTemp294 = if (F32::abs(fRec84) > 1e+06) as i32 != 0 {0.0} else {fRec84} * fTemp63;
												}
													let mut fTemp295: F32 = (1.0 - fTemp254) * fTemp63 * fTemp294;
													let mut fTemp296: F32 = if iTemp20 != 0 {fTemp253} else {fTemp295 + fTemp254 * fTemp253};
													let mut iTemp297: i32 = (fTemp64 >= 19999.0) as i32;
													let mut iTemp298: i32 = (fTemp66 >= 19999.0) as i32;
													let mut fTemp299: F32 = F32::max(0.0, F32::min(1.0, 0.00025006253 * (fTemp66 + -1.6e+04)));
													if (fTemp67 != 0.0) as i32 != 0 {
														fTemp300 = F32::abs(0.5 * self.fRec89[1]);
														fTemp301 = ((fTemp300 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp300)) + ((fTemp300 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp300) / F32::max(fTemp300, 0.001);
														fTemp302 = F32::max(1e+01, F32::min(self.fConst5, fTemp66));
														fTemp303 = F32::tan(self.fConst6 * fTemp302);
														fTemp304 = fTemp303 * fTemp301;
														fTemp305 = fTemp304 + 1.0;
														fTemp306 = F32::abs(0.5 * self.fRec92[1]);
														fTemp307 = ((fTemp306 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp306)) + ((fTemp306 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp306) / F32::max(fTemp306, 0.001);
														fTemp308 = fTemp303 * fTemp307;
														fTemp309 = fTemp308 + 1.0;
														fTemp310 = F32::abs(0.5 * self.fRec91[1]);
														fTemp311 = ((fTemp310 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp310)) + ((fTemp310 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp310) / F32::max(fTemp310, 0.001);
														fTemp312 = fTemp303 * fTemp311;
														fTemp313 = fTemp312 + 1.0;
														fTemp314 = F32::abs(0.5 * self.fRec90[1]);
														fTemp315 = ((fTemp314 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp314)) + ((fTemp314 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp314) / F32::max(fTemp314, 0.001);
														fTemp316 = fTemp303 * fTemp315;
														fTemp317 = fTemp316 + 1.0;
														fTemp318 = fTemp305 * fTemp317 * fTemp313;
														fTemp319 = F32::abs(self.fRec93[1]);
														fTemp320 = ((fTemp319 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp319)) + ((fTemp319 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp319) / F32::max(fTemp319, 0.001);
														fTemp321 = FxDsp_faustpower4_f(1.0 - F32::powf(F32::min(0.5, 0.54970527 / fTemp302), fTemp69));
														fTemp322 = FxDsp_faustpower4_f(fTemp303);
														fTemp323 = fTemp309 * (4.0 * (fTemp322 * fTemp301 * fTemp321 * fTemp320 * fTemp315 * fTemp311 * fTemp307 / (fTemp318 * fTemp309)) + 1.0);
														fTemp324 = self.fRec88[1] + fTemp308 * (self.fRec87[1] + fTemp312 * (self.fRec86[1] + fTemp316 * self.fRec85[1] / fTemp305) / fTemp317) / fTemp313 + fTemp253 * fTemp322 * fTemp301 * fTemp315 * fTemp311 * fTemp307 / fTemp318;
														fTemp325 = fTemp321 * fTemp320 * fTemp324 / fTemp323;
														fTemp326 = 4.0 * fTemp325;
														fTemp327 = self.fRec85[1] + fTemp304 * (fTemp253 - fTemp326);
														fTemp328 = fTemp327 / fTemp305;
														fTemp329 = 2.0 * fTemp328 - self.fRec85[1];
														self.fRec85[0] = if (F32::abs(fTemp329) > 1e+06) as i32 != 0 {0.0} else {fTemp329};
														fTemp330 = self.fRec86[1] + fTemp316 * fTemp327 / fTemp305;
														fTemp331 = fTemp330 / fTemp317;
														fTemp332 = 2.0 * fTemp331 - self.fRec86[1];
														self.fRec86[0] = if (F32::abs(fTemp332) > 1e+06) as i32 != 0 {0.0} else {fTemp332};
														fTemp333 = (self.fRec87[1] + fTemp312 * fTemp330 / fTemp317) / fTemp313;
														fTemp334 = 2.0 * fTemp333 - self.fRec87[1];
														self.fRec87[0] = if (F32::abs(fTemp334) > 1e+06) as i32 != 0 {0.0} else {fTemp334};
														fTemp335 = fTemp324 / fTemp323;
														fTemp336 = 2.0 * fTemp335 - self.fRec88[1];
														self.fRec88[0] = if (F32::abs(fTemp336) > 1e+06) as i32 != 0 {0.0} else {fTemp336};
														self.fRec89[0] = fTemp253 - (fTemp326 + fTemp328);
														self.fRec90[0] = fTemp328 - fTemp331;
														self.fRec91[0] = fTemp331 - fTemp333;
														self.fRec92[0] = fTemp333 - fTemp335;
														self.fRec93[0] = fTemp335;
														fRec94 = 6.0 * fTemp331 + fTemp253 + fTemp335 - 4.0 * (fTemp333 + fTemp325 + fTemp328);
														fTemp337 = if (F32::abs(fRec94) > 1e+06) as i32 != 0 {0.0} else {fRec94} * fTemp67;
													}
														let mut fTemp338: F32 = (1.0 - fTemp299) * fTemp67 * fTemp337;
														let mut fTemp339: F32 = if iTemp298 != 0 {fTemp253} else {fTemp338 + fTemp253 * fTemp299};
														let mut fTemp340: F32 = F32::max(0.0, F32::min(1.0, 0.00025006253 * (fTemp64 + -1.6e+04)));
														if (fTemp65 != 0.0) as i32 != 0 {
															fTemp341 = F32::abs(0.5 * self.fRec99[1]);
															fTemp342 = ((fTemp341 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp341)) + ((fTemp341 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp341) / F32::max(fTemp341, 0.001);
															fTemp343 = F32::max(1e+01, F32::min(self.fConst5, fTemp64));
															fTemp344 = F32::tan(self.fConst6 * fTemp343);
															fTemp345 = fTemp344 * fTemp342;
															fTemp346 = fTemp345 + 1.0;
															fTemp347 = F32::abs(0.5 * self.fRec102[1]);
															fTemp348 = ((fTemp347 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp347)) + ((fTemp347 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp347) / F32::max(fTemp347, 0.001);
															fTemp349 = fTemp344 * fTemp348;
															fTemp350 = fTemp349 + 1.0;
															fTemp351 = F32::abs(0.5 * self.fRec101[1]);
															fTemp352 = ((fTemp351 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp351)) + ((fTemp351 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp351) / F32::max(fTemp351, 0.001);
															fTemp353 = fTemp344 * fTemp352;
															fTemp354 = fTemp353 + 1.0;
															fTemp355 = F32::abs(0.5 * self.fRec100[1]);
															fTemp356 = ((fTemp355 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp355)) + ((fTemp355 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp355) / F32::max(fTemp355, 0.001);
															fTemp357 = fTemp344 * fTemp356;
															fTemp358 = fTemp357 + 1.0;
															fTemp359 = fTemp346 * fTemp358 * fTemp354;
															fTemp360 = F32::abs(self.fRec103[1]);
															fTemp361 = ((fTemp360 < 0.001) as i32) as u32 as F32 * (1.0 - 0.33333334 * FxDsp_faustpower2_f(fTemp360)) + ((fTemp360 >= 0.001) as i32) as u32 as F32 * F32::tanh(fTemp360) / F32::max(fTemp360, 0.001);
															fTemp362 = FxDsp_faustpower4_f(1.0 - F32::powf(F32::min(0.5, 0.54970527 / fTemp343), fTemp152));
															fTemp363 = FxDsp_faustpower4_f(fTemp344) * fTemp342;
															fTemp364 = fTemp350 * (4.0 * (fTemp363 * fTemp362 * fTemp361 * fTemp356 * fTemp352 * fTemp348 / (fTemp359 * fTemp350)) + 1.0);
															fTemp365 = self.fRec98[1] + fTemp349 * (self.fRec97[1] + fTemp353 * (self.fRec96[1] + fTemp357 * self.fRec95[1] / fTemp346) / fTemp358) / fTemp354 + fTemp363 * fTemp339 * fTemp356 * fTemp352 * fTemp348 / fTemp359;
															fTemp366 = fTemp362 * fTemp361;
															fTemp367 = 4.0 * (fTemp366 * fTemp365 / fTemp364);
															fTemp368 = self.fRec95[1] + fTemp345 * (fTemp339 - fTemp367);
															fTemp369 = fTemp368 / fTemp346;
															fTemp370 = 2.0 * fTemp369 - self.fRec95[1];
															self.fRec95[0] = if (F32::abs(fTemp370) > 1e+06) as i32 != 0 {0.0} else {fTemp370};
															fTemp371 = self.fRec96[1] + fTemp357 * fTemp368 / fTemp346;
															fTemp372 = fTemp371 / fTemp358;
															fTemp373 = 2.0 * fTemp372 - self.fRec96[1];
															self.fRec96[0] = if (F32::abs(fTemp373) > 1e+06) as i32 != 0 {0.0} else {fTemp373};
															fTemp374 = (self.fRec97[1] + fTemp353 * fTemp371 / fTemp358) / fTemp354;
															fTemp375 = 2.0 * fTemp374 - self.fRec97[1];
															self.fRec97[0] = if (F32::abs(fTemp375) > 1e+06) as i32 != 0 {0.0} else {fTemp375};
															fTemp376 = fTemp365 / fTemp364;
															fTemp377 = 2.0 * fTemp376 - self.fRec98[1];
															self.fRec98[0] = if (F32::abs(fTemp377) > 1e+06) as i32 != 0 {0.0} else {fTemp377};
															self.fRec99[0] = fTemp339 - (fTemp367 + fTemp369);
															self.fRec100[0] = fTemp369 - fTemp372;
															self.fRec101[0] = fTemp372 - fTemp374;
															self.fRec102[0] = fTemp374 - fTemp376;
															self.fRec103[0] = fTemp376;
															fRec104 = fTemp365 * (2.0 * fTemp366 + 1.0) / fTemp364;
															fTemp378 = if (F32::abs(fRec104) > 1e+06) as i32 != 0 {0.0} else {fRec104} * fTemp65;
														}
															let mut fTemp379: F32 = (1.0 - fTemp340) * fTemp65 * fTemp378;
															let mut fTemp380: F32 = F32::max(0.0, 2e+01 * F32::log10(F32::max(1.1754944e-38, F32::abs(fTemp296 + fSlow33 * (if iTemp297 != 0 {fTemp339} else {fTemp379 + fTemp340 * fTemp339} - fTemp296)) + 1e-09)) - if iTemp15 != 0 {-(4e+01 * fTemp16)} else {self.fRec12[0]});
															let mut fTemp381: F32 = if ((0.75 * fTemp380) > self.fRec13[1]) as i32 != 0 {fSlow92} else {fSlow91};
															self.fRec13[0] = self.fRec13[1] * fTemp381 + 0.75 * fTemp380 * (1.0 - fTemp381);
															let mut fTemp382: F32 = F32::powf(1e+01, -0.05 * (self.fRec13[0] + 0.375 * if iTemp15 != 0 {-4e+01 * fTemp16} else {self.fRec12[0]}));
															let mut fTemp383: F32 = if iTemp24 != 0 {fTemp243 * (1.0 - fTemp244 * (1.0 - fTemp246))} else {fTemp243};
															let mut fTemp384: F32 = if iTemp22 != 0 {fTemp251 + fTemp252 * fTemp383} else {fTemp383};
															let mut fTemp385: F32 = if iTemp20 != 0 {fTemp384} else {fTemp295 + fTemp254 * fTemp384};
															let mut fTemp386: F32 = if iTemp298 != 0 {fTemp384} else {fTemp338 + fTemp299 * fTemp384};
															let mut fTemp387: F32 = fTemp385 + fSlow33 * (if iTemp297 != 0 {fTemp386} else {fTemp379 + fTemp340 * fTemp386} - fTemp385);
															let mut fTemp388: F32 = (iTemp14) as F32;
															if (fTemp388 != 0.0) as i32 != 0 {
																fTemp389 = F32::max(0.0, F32::min(1.0, fTemp10));
																fTemp390 = F32::powf(4e+01, F32::max(0.0, F32::min(1.0, 1.25 * (fTemp389 + -0.2))));
																fTemp391 = self.fRec105[1] + self.fConst26 * fTemp390;
																self.fRec105[0] = if iTemp0 != 0 {0.0} else {fTemp391 - F32::floor(fTemp391)};
																fTemp392 = (1.0 - (iTemp13) as F32 * (1.0 - F32::max(0.0, F32::min(1.0, 1e+03 * (0.001 * (fTemp12 + 1.0) - fTemp5))))) * (1.0 - 0.5 * (iTemp11) as F32 * F32::max(0.0, F32::min(1.0, 5.0 * fTemp389)) * (1.0 - F32::max(-1.0, F32::min(1.0, F32::cos(6.2831855 * self.fRec105[0]) * F32::max(1.0, 106.103294 / fTemp390))))) * fTemp388;
															}
																*output0 = if iTemp14 != 0 {fTemp392 * fTemp387 * fTemp382} else {fTemp387 * fTemp382};
																self.iVec0[1] = self.iVec0[0];
																self.fVec1[1] = self.fVec1[0];
																self.fRec0[1] = self.fRec0[0];
																self.fRec1[1] = self.fRec1[0];
																self.fRec2[1] = self.fRec2[0];
																self.fRec3[1] = self.fRec3[0];
																self.iRec4[1] = self.iRec4[0];
																self.fRec5[1] = self.fRec5[0];
																self.fRec6[1] = self.fRec6[0];
																self.fRec7[1] = self.fRec7[0];
																self.iRec8[1] = self.iRec8[0];
																self.fRec9[1] = self.fRec9[0];
																self.fRec10[1] = self.fRec10[0];
																self.fRec11[1] = self.fRec11[0];
																self.fRec12[1] = self.fRec12[0];
																self.fRec14[1] = self.fRec14[0];
																self.fRec15[1] = self.fRec15[0];
																self.fRec16[1] = self.fRec16[0];
																self.fRec17[1] = self.fRec17[0];
																self.fRec18[1] = self.fRec18[0];
																self.fRec19[1] = self.fRec19[0];
																self.fRec20[1] = self.fRec20[0];
																self.fRec21[1] = self.fRec21[0];
																self.fRec22[1] = self.fRec22[0];
																self.fRec23[1] = self.fRec23[0];
																self.fRec25[1] = self.fRec25[0];
																self.fRec24[1] = self.fRec24[0];
																self.fRec37[1] = self.fRec37[0];
																self.fRec38[1] = self.fRec38[0];
																if ((fTemp67 != 0.0) as i32) | (((fTemp65 != 0.0) as i32) | (((fTemp63 != 0.0) as i32) | (((fTemp36 != 0.0) as i32) | (((fTemp62 != 0.0) as i32) | ((fTemp59 != 0.0) as i32))))) != 0 {
																	self.fRec36[1] = self.fRec36[0];
																	self.fRec39[1] = self.fRec39[0];
																}
																	if (fTemp36 != 0.0) as i32 != 0 {
																		self.fRec26[1] = self.fRec26[0];
																		self.fRec27[1] = self.fRec27[0];
																		self.fRec28[1] = self.fRec28[0];
																		self.fRec29[1] = self.fRec29[0];
																		self.fRec30[1] = self.fRec30[0];
																		self.fRec31[1] = self.fRec31[0];
																		self.fRec32[1] = self.fRec32[0];
																		self.fRec33[1] = self.fRec33[0];
																		self.fRec34[1] = self.fRec34[0];
																	}
																		if (fTemp59 != 0.0) as i32 != 0 {
																			self.fRec40[1] = self.fRec40[0];
																			self.fRec41[1] = self.fRec41[0];
																			self.fRec42[1] = self.fRec42[0];
																			self.fRec43[1] = self.fRec43[0];
																			self.fRec44[1] = self.fRec44[0];
																			self.fRec45[1] = self.fRec45[0];
																			self.fRec46[1] = self.fRec46[0];
																			self.fRec47[1] = self.fRec47[0];
																			self.fRec48[1] = self.fRec48[0];
																		}
																			if (fTemp62 != 0.0) as i32 != 0 {
																				self.fRec50[1] = self.fRec50[0];
																				self.fRec51[1] = self.fRec51[0];
																				self.fRec52[1] = self.fRec52[0];
																				self.fRec53[1] = self.fRec53[0];
																				self.fRec54[1] = self.fRec54[0];
																				self.fRec55[1] = self.fRec55[0];
																				self.fRec56[1] = self.fRec56[0];
																				self.fRec57[1] = self.fRec57[0];
																				self.fRec58[1] = self.fRec58[0];
																			}
																				self.fVec2[1] = self.fVec2[0];
																				self.fRec64[1] = self.fRec64[0];
																				self.fVec3[1] = self.fVec3[0];
																				self.fRec63[1] = self.fRec63[0];
																				self.fVec4[1] = self.fVec4[0];
																				if (fTemp226 != 0.0) as i32 != 0 {
																					self.fRec65[1] = self.fRec65[0];
																				}
																					self.fVec5[1] = self.fVec5[0];
																					self.fRec62[1] = self.fRec62[0];
																					self.fVec6[1] = self.fVec6[0];
																					self.fRec61[1] = self.fRec61[0];
																					self.fRec60[1] = self.fRec60[0];
																					self.fVec7[1] = self.fVec7[0];
																					self.fRec66[1] = self.fRec66[0];
																					self.fRec67[1] = self.fRec67[0];
																					self.fRec68[1] = self.fRec68[0];
																					self.IOTA0 = i32::wrapping_add(self.IOTA0, 1);
																					self.fVec8[1] = self.fVec8[0];
																					self.fRec74[1] = self.fRec74[0];
																					self.fRec73[1] = self.fRec73[0];
																					self.fRec72[1] = self.fRec72[0];
																					self.fRec71[1] = self.fRec71[0];
																					self.fRec70[1] = self.fRec70[0];
																					if (fTemp63 != 0.0) as i32 != 0 {
																						self.fRec75[1] = self.fRec75[0];
																						self.fRec76[1] = self.fRec76[0];
																						self.fRec77[1] = self.fRec77[0];
																						self.fRec78[1] = self.fRec78[0];
																						self.fRec79[1] = self.fRec79[0];
																						self.fRec80[1] = self.fRec80[0];
																						self.fRec81[1] = self.fRec81[0];
																						self.fRec82[1] = self.fRec82[0];
																						self.fRec83[1] = self.fRec83[0];
																					}
																						if (fTemp67 != 0.0) as i32 != 0 {
																							self.fRec85[1] = self.fRec85[0];
																							self.fRec86[1] = self.fRec86[0];
																							self.fRec87[1] = self.fRec87[0];
																							self.fRec88[1] = self.fRec88[0];
																							self.fRec89[1] = self.fRec89[0];
																							self.fRec90[1] = self.fRec90[0];
																							self.fRec91[1] = self.fRec91[0];
																							self.fRec92[1] = self.fRec92[0];
																							self.fRec93[1] = self.fRec93[0];
																						}
																							if (fTemp65 != 0.0) as i32 != 0 {
																								self.fRec95[1] = self.fRec95[0];
																								self.fRec96[1] = self.fRec96[0];
																								self.fRec97[1] = self.fRec97[0];
																								self.fRec98[1] = self.fRec98[0];
																								self.fRec99[1] = self.fRec99[0];
																								self.fRec100[1] = self.fRec100[0];
																								self.fRec101[1] = self.fRec101[0];
																								self.fRec102[1] = self.fRec102[0];
																								self.fRec103[1] = self.fRec103[0];
																							}
																								self.fRec13[1] = self.fRec13[0];
																								if (fTemp388 != 0.0) as i32 != 0 {
																									self.fRec105[1] = self.fRec105[0];
																								}
																								}
																								self.fTempPerm0 = fTemp37;
																								self.fTempPerm1 = fTemp38;
																								self.fTempPerm2 = fTemp39;
																								self.fTempPerm3 = fTemp40;
																								self.fTempPerm4 = fTemp41;
																								self.fTempPerm5 = fTemp42;
																								self.fTempPerm6 = fTemp43;
																								self.fTempPerm7 = fTemp44;
																								self.fTempPerm8 = fTemp45;
																								self.fTempPerm9 = fTemp46;
																								self.fTempPerm10 = fTemp47;
																								self.fTempPerm11 = fTemp48;
																								self.fTempPerm12 = fTemp49;
																								self.fTempPerm13 = fTemp50;
																								self.fTempPerm14 = fTemp51;
																								self.fTempPerm15 = fTemp52;
																								self.fTempPerm16 = fTemp53;
																								self.fTempPerm17 = fTemp54;
																								self.fTempPerm18 = fTemp55;
																								self.fTempPerm19 = fTemp56;
																								self.fTempPerm20 = fTemp57;
																								self.fTempPerm21 = fTemp68;
																								self.fTempPerm22 = fTemp69;
																								self.fTempPerm23 = fTemp70;
																								self.fTempPerm24 = fTemp71;
																								self.fTempPerm25 = fTemp72;
																								self.fTempPerm26 = fTemp73;
																								self.fTempPerm27 = fTemp74;
																								self.fTempPerm28 = fTemp75;
																								self.fTempPerm29 = fTemp76;
																								self.fTempPerm30 = fTemp77;
																								self.fTempPerm31 = fTemp78;
																								self.fTempPerm32 = fTemp79;
																								self.fTempPerm33 = fTemp80;
																								self.fTempPerm34 = fTemp81;
																								self.fTempPerm35 = fTemp82;
																								self.fTempPerm36 = fTemp83;
																								self.fTempPerm37 = fTemp84;
																								self.fTempPerm38 = fTemp85;
																								self.fTempPerm39 = fTemp86;
																								self.fTempPerm40 = fTemp87;
																								self.fTempPerm41 = fTemp88;
																								self.fTempPerm42 = fTemp91;
																								self.fTempPerm43 = fTemp92;
																								self.fTempPerm44 = fTemp93;
																								self.fTempPerm45 = fTemp94;
																								self.fTempPerm46 = fTemp95;
																								self.fTempPerm47 = fTemp96;
																								self.fTempPerm48 = fTemp97;
																								self.fTempPerm49 = fTemp98;
																								self.fTempPerm50 = fTemp99;
																								self.fTempPerm51 = fTemp100;
																								self.fTempPerm52 = fTemp101;
																								self.fTempPerm53 = fTemp102;
																								self.fTempPerm54 = fTemp103;
																								self.fTempPerm55 = fTemp104;
																								self.fTempPerm56 = fTemp105;
																								self.fTempPerm57 = fTemp106;
																								self.fTempPerm58 = fTemp107;
																								self.fTempPerm59 = fTemp108;
																								self.fTempPerm60 = fTemp109;
																								self.fTempPerm61 = fTemp110;
																								self.fTempPerm62 = fTemp111;
																								self.fTempPerm63 = fTemp112;
																								self.fTempPerm64 = fTemp113;
																								self.fTempPerm65 = fTemp114;
																								self.fTempPerm66 = fTemp115;
																								self.fTempPerm67 = fTemp116;
																								self.fTempPerm68 = fTemp117;
																								self.fTempPerm69 = fTemp118;
																								self.fTempPerm70 = fTemp119;
																								self.fTempPerm71 = fTemp120;
																								self.fTempPerm72 = fTemp121;
																								self.fTempPerm73 = fTemp122;
																								self.fTempPerm74 = fTemp123;
																								self.fTempPerm75 = fTemp124;
																								self.fTempPerm76 = fTemp125;
																								self.fTempPerm77 = fTemp126;
																								self.fTempPerm78 = fTemp127;
																								self.fTempPerm79 = fTemp128;
																								self.fTempPerm80 = fTemp131;
																								self.fTempPerm81 = fTemp132;
																								self.fTempPerm82 = fTemp133;
																								self.fTempPerm83 = fTemp134;
																								self.fTempPerm84 = fTemp135;
																								self.fTempPerm85 = fTemp136;
																								self.fTempPerm86 = fTemp137;
																								self.fTempPerm87 = fTemp138;
																								self.fTempPerm88 = fTemp139;
																								self.fTempPerm89 = fTemp140;
																								self.fTempPerm90 = fTemp141;
																								self.fTempPerm91 = fTemp142;
																								self.fTempPerm92 = fTemp143;
																								self.fTempPerm93 = fTemp144;
																								self.fTempPerm94 = fTemp145;
																								self.fTempPerm95 = fTemp146;
																								self.fTempPerm96 = fTemp147;
																								self.fTempPerm97 = fTemp148;
																								self.fTempPerm98 = fTemp149;
																								self.fTempPerm99 = fTemp150;
																								self.fTempPerm100 = fTemp151;
																								self.fTempPerm101 = fTemp152;
																								self.fTempPerm102 = fTemp153;
																								self.fTempPerm103 = fTemp154;
																								self.fTempPerm104 = fTemp155;
																								self.fTempPerm105 = fTemp156;
																								self.fTempPerm106 = fTemp157;
																								self.fTempPerm107 = fTemp158;
																								self.fTempPerm108 = fTemp159;
																								self.fTempPerm109 = fTemp160;
																								self.fTempPerm110 = fTemp161;
																								self.fTempPerm111 = fTemp162;
																								self.fTempPerm112 = fTemp163;
																								self.fTempPerm113 = fTemp164;
																								self.fTempPerm114 = fTemp165;
																								self.fTempPerm115 = fTemp166;
																								self.fTempPerm116 = fTemp167;
																								self.fTempPerm117 = fTemp168;
																								self.fTempPerm118 = fTemp169;
																								self.fTempPerm119 = fTemp227;
																								self.fTempPerm120 = fTemp228;
																								self.fTempPerm121 = fTemp229;
																								self.fTempPerm122 = fTemp230;
																								self.fTempPerm123 = fTemp231;
																								self.fTempPerm124 = fTemp232;
																								self.fTempPerm125 = fTemp233;
																								self.fTempPerm126 = fTemp234;
																								self.fTempPerm127 = fTemp235;
																								self.fTempPerm128 = fTemp236;
																								self.fTempPerm129 = fTemp255;
																								self.fTempPerm130 = fTemp256;
																								self.fTempPerm131 = fTemp257;
																								self.fTempPerm132 = fTemp258;
																								self.fTempPerm133 = fTemp259;
																								self.fTempPerm134 = fTemp260;
																								self.fTempPerm135 = fTemp261;
																								self.fTempPerm136 = fTemp262;
																								self.fTempPerm137 = fTemp263;
																								self.fTempPerm138 = fTemp264;
																								self.fTempPerm139 = fTemp265;
																								self.fTempPerm140 = fTemp266;
																								self.fTempPerm141 = fTemp267;
																								self.fTempPerm142 = fTemp268;
																								self.fTempPerm143 = fTemp269;
																								self.fTempPerm144 = fTemp270;
																								self.fTempPerm145 = fTemp271;
																								self.fTempPerm146 = fTemp272;
																								self.fTempPerm147 = fTemp273;
																								self.fTempPerm148 = fTemp274;
																								self.fTempPerm149 = fTemp275;
																								self.fTempPerm150 = fTemp276;
																								self.fTempPerm151 = fTemp277;
																								self.fTempPerm152 = fTemp278;
																								self.fTempPerm153 = fTemp279;
																								self.fTempPerm154 = fTemp280;
																								self.fTempPerm155 = fTemp281;
																								self.fTempPerm156 = fTemp282;
																								self.fTempPerm157 = fTemp283;
																								self.fTempPerm158 = fTemp284;
																								self.fTempPerm159 = fTemp285;
																								self.fTempPerm160 = fTemp286;
																								self.fTempPerm161 = fTemp287;
																								self.fTempPerm162 = fTemp288;
																								self.fTempPerm163 = fTemp289;
																								self.fTempPerm164 = fTemp290;
																								self.fTempPerm165 = fTemp291;
																								self.fTempPerm166 = fTemp292;
																								self.fTempPerm167 = fTemp293;
																								self.fTempPerm168 = fTemp294;
																								self.fTempPerm169 = fTemp300;
																								self.fTempPerm170 = fTemp301;
																								self.fTempPerm171 = fTemp302;
																								self.fTempPerm172 = fTemp303;
																								self.fTempPerm173 = fTemp304;
																								self.fTempPerm174 = fTemp305;
																								self.fTempPerm175 = fTemp306;
																								self.fTempPerm176 = fTemp307;
																								self.fTempPerm177 = fTemp308;
																								self.fTempPerm178 = fTemp309;
																								self.fTempPerm179 = fTemp310;
																								self.fTempPerm180 = fTemp311;
																								self.fTempPerm181 = fTemp312;
																								self.fTempPerm182 = fTemp313;
																								self.fTempPerm183 = fTemp314;
																								self.fTempPerm184 = fTemp315;
																								self.fTempPerm185 = fTemp316;
																								self.fTempPerm186 = fTemp317;
																								self.fTempPerm187 = fTemp318;
																								self.fTempPerm188 = fTemp319;
																								self.fTempPerm189 = fTemp320;
																								self.fTempPerm190 = fTemp321;
																								self.fTempPerm191 = fTemp322;
																								self.fTempPerm192 = fTemp323;
																								self.fTempPerm193 = fTemp324;
																								self.fTempPerm194 = fTemp325;
																								self.fTempPerm195 = fTemp326;
																								self.fTempPerm196 = fTemp327;
																								self.fTempPerm197 = fTemp328;
																								self.fTempPerm198 = fTemp329;
																								self.fTempPerm199 = fTemp330;
																								self.fTempPerm200 = fTemp331;
																								self.fTempPerm201 = fTemp332;
																								self.fTempPerm202 = fTemp333;
																								self.fTempPerm203 = fTemp334;
																								self.fTempPerm204 = fTemp335;
																								self.fTempPerm205 = fTemp336;
																								self.fTempPerm206 = fTemp337;
																								self.fTempPerm207 = fTemp341;
																								self.fTempPerm208 = fTemp342;
																								self.fTempPerm209 = fTemp343;
																								self.fTempPerm210 = fTemp344;
																								self.fTempPerm211 = fTemp345;
																								self.fTempPerm212 = fTemp346;
																								self.fTempPerm213 = fTemp347;
																								self.fTempPerm214 = fTemp348;
																								self.fTempPerm215 = fTemp349;
																								self.fTempPerm216 = fTemp350;
																								self.fTempPerm217 = fTemp351;
																								self.fTempPerm218 = fTemp352;
																								self.fTempPerm219 = fTemp353;
																								self.fTempPerm220 = fTemp354;
																								self.fTempPerm221 = fTemp355;
																								self.fTempPerm222 = fTemp356;
																								self.fTempPerm223 = fTemp357;
																								self.fTempPerm224 = fTemp358;
																								self.fTempPerm225 = fTemp359;
																								self.fTempPerm226 = fTemp360;
																								self.fTempPerm227 = fTemp361;
																								self.fTempPerm228 = fTemp362;
																								self.fTempPerm229 = fTemp363;
																								self.fTempPerm230 = fTemp364;
																								self.fTempPerm231 = fTemp365;
																								self.fTempPerm232 = fTemp366;
																								self.fTempPerm233 = fTemp367;
																								self.fTempPerm234 = fTemp368;
																								self.fTempPerm235 = fTemp369;
																								self.fTempPerm236 = fTemp370;
																								self.fTempPerm237 = fTemp371;
																								self.fTempPerm238 = fTemp372;
																								self.fTempPerm239 = fTemp373;
																								self.fTempPerm240 = fTemp374;
																								self.fTempPerm241 = fTemp375;
																								self.fTempPerm242 = fTemp376;
																								self.fTempPerm243 = fTemp377;
																								self.fTempPerm244 = fTemp378;
																								self.fTempPerm245 = fTemp389;
																								self.fTempPerm246 = fTemp390;
																								self.fTempPerm247 = fTemp391;
																								self.fTempPerm248 = fTemp392;
																							}

}

