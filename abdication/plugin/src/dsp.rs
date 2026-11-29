/* ------------------------------------------------------------
name: "plugin-voice"
Code generated with Faust 2.70.3 (https://faust.grame.fr)
Compilation options: -lang rust -ct 1 -cn VoiceDsp -es 1 -mcd 16 -mdd 1024 -mdy 33 -single -ftz 0
------------------------------------------------------------ */

fn VoiceDsp_faustpower3_f(value: F32) -> F32 {
	return value * value * value;
}
fn VoiceDsp_faustpower4_f(value: F32) -> F32 {
	return value * value * value * value;
}
fn VoiceDsp_faustpower2_f(value: F32) -> F32 {
	return value * value;
}

#[cfg_attr(feature = "default-boxed", derive(default_boxed::DefaultBoxed))]
#[repr(C)]
pub struct VoiceDsp {
	fButton0: F32,
	fVec0: [F32;2],
	iVec1: [i32;2],
	fHslider0: F32,
	fVec2: [F32;2],
	fHslider1: F32,
	fRec0: [F32;2],
	fRec1: [F32;2],
	iTempPerm0: i32,
	fHslider2: F32,
	iRec3: [i32;2],
	iTempPerm1: i32,
	fSampleRate: i32,
	fConst1: F32,
	fConst3: F32,
	fRec2: [F32;2],
	fConst4: F32,
	fHslider3: F32,
	fRec4: [F32;2],
	fConst5: F32,
	fTempPerm2: F32,
	fRec6: [F32;2],
	fHslider4: F32,
	fVslider0: F32,
	fRec7: [F32;2],
	fConst6: F32,
	fVslider1: F32,
	fRec8: [F32;2],
	fVslider2: F32,
	fVslider3: F32,
	fRec9: [F32;2],
	fHslider5: F32,
	fRec5: [F32;2],
	fHslider6: F32,
	fVec3: [F32;2],
	fRec15: [F32;2],
	fRec16: [F32;2],
	fConst7: F32,
	fHslider7: F32,
	fVec4: [F32;2],
	fRec17: [F32;2],
	fRec18: [F32;2],
	iRec19: [i32;2],
	fHslider8: F32,
	fRec20: [F32;2],
	fEntry0: F32,
	fCheckbox0: F32,
	fHslider9: F32,
	fVec5: [F32;2],
	fRec21: [F32;2],
	fRec22: [F32;2],
	fTempPerm3: F32,
	iTempPerm4: i32,
	fHslider10: F32,
	fRec28: [F32;2],
	fEntry1: F32,
	fHslider11: F32,
	fVec6: [F32;2],
	fRec29: [F32;2],
	fRec30: [F32;2],
	fTempPerm5: F32,
	fTempPerm6: F32,
	fConst8: F32,
	fTempPerm7: F32,
	fRec33: [F32;2],
	fRec32: [F32;2],
	fTempPerm8: F32,
	fVec7: [F32;2],
	fRec31: [F32;2],
	fTempPerm9: F32,
	fHslider12: F32,
	fVec8: [F32;2],
	fRec34: [F32;2],
	fRec35: [F32;2],
	fTempPerm10: F32,
	fTempPerm11: F32,
	fTempPerm12: F32,
	fTempPerm13: F32,
	fTempPerm14: F32,
	fTempPerm15: F32,
	fHslider13: F32,
	fVec9: [F32;2],
	fRec36: [F32;2],
	fRec37: [F32;2],
	fTempPerm16: F32,
	fTempPerm17: F32,
	fTempPerm18: F32,
	fTempPerm19: F32,
	fTempPerm20: F32,
	fRec23: [F32;2],
	fTempPerm21: F32,
	fTempPerm22: F32,
	fRec24: [F32;2],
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
	fRec38: [F32;2],
	fTempPerm33: F32,
	fTempPerm34: F32,
	fRec39: [F32;2],
	fTempPerm35: F32,
	fTempPerm36: F32,
	fTempPerm37: F32,
	fTempPerm38: F32,
	fTempPerm39: F32,
	fTempPerm40: F32,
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
	fRec43: [F32;2],
	fTempPerm72: F32,
	fTempPerm73: F32,
	fRec44: [F32;2],
	fTempPerm74: F32,
	fTempPerm75: F32,
	fRec45: [F32;2],
	fTempPerm76: F32,
	fTempPerm77: F32,
	fRec46: [F32;2],
	fTempPerm78: F32,
	fTempPerm79: F32,
	fTempPerm80: F32,
	fTempPerm81: F32,
	fRec47: [F32;2],
	fTempPerm82: F32,
	fTempPerm83: F32,
	fTempPerm84: F32,
	fTempPerm85: F32,
	fRec48: [F32;2],
	fTempPerm86: F32,
	fTempPerm87: F32,
	fTempPerm88: F32,
	fTempPerm89: F32,
	fRec49: [F32;2],
	fTempPerm90: F32,
	fTempPerm91: F32,
	fTempPerm92: F32,
	fTempPerm93: F32,
	fRec50: [F32;2],
	fRec51: [F32;2],
	fRec52: [F32;2],
	fRec53: [F32;2],
	fRec54: [F32;2],
	fTempPerm94: F32,
	fTempPerm95: F32,
	fRec55: [F32;2],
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
	fTempPerm111: F32,
	fTempPerm112: F32,
	fTempPerm113: F32,
	fTempPerm114: F32,
	fTempPerm115: F32,
	fTempPerm116: F32,
	fTempPerm117: F32,
	fTempPerm118: F32,
	fTempPerm119: F32,
	fRec57: [F32;2],
	fTempPerm120: F32,
	fTempPerm121: F32,
	fRec58: [F32;2],
	fTempPerm122: F32,
	fTempPerm123: F32,
	fRec59: [F32;2],
	fTempPerm124: F32,
	fTempPerm125: F32,
	fRec60: [F32;2],
	fTempPerm126: F32,
	fTempPerm127: F32,
	fRec61: [F32;2],
	fTempPerm128: F32,
	fTempPerm129: F32,
	fTempPerm130: F32,
	fRec62: [F32;2],
	fTempPerm131: F32,
	fTempPerm132: F32,
	fTempPerm133: F32,
	fRec63: [F32;2],
	fTempPerm134: F32,
	fTempPerm135: F32,
	fTempPerm136: F32,
	fRec64: [F32;2],
	fRec65: [F32;2],
	fRec66: [F32;2],
	fRec67: [F32;2],
	fTempPerm137: F32,
	fTempPerm138: F32,
	fRec68: [F32;2],
	fRec69: [F32;2],
	fTempPerm139: F32,
	fTempPerm140: F32,
	fTempPerm141: F32,
	fConst9: F32,
	fTempPerm142: F32,
	fConst10: F32,
	fTempPerm143: F32,
	fTempPerm144: F32,
	fTempPerm145: F32,
	fRec71: [F32;2],
	fTempPerm146: F32,
	fTempPerm147: F32,
	fRec72: [F32;2],
	fTempPerm148: F32,
	fTempPerm149: F32,
	fTempPerm150: F32,
	fTempPerm151: F32,
	fTempPerm152: F32,
	fTempPerm153: F32,
	fTempPerm154: F32,
	fRec76: [F32;2],
	fTempPerm155: F32,
	fTempPerm156: F32,
	fRec77: [F32;2],
	fTempPerm157: F32,
	fTempPerm158: F32,
	fTempPerm159: F32,
	fTempPerm160: F32,
	fTempPerm161: F32,
	fRec10: [F32;2],
	fRec11: [F32;2],
	fRec12: [F32;2],
	fRec13: [F32;2],
	fHslider14: F32,
}

impl FaustDsp for VoiceDsp {
	type T = F32;
		
	fn new() -> VoiceDsp { 
		VoiceDsp {
			fButton0: 0.0,
			fVec0: [0.0;2],
			iVec1: [0;2],
			fHslider0: 0.0,
			fVec2: [0.0;2],
			fHslider1: 0.0,
			fRec0: [0.0;2],
			fRec1: [0.0;2],
			iTempPerm0: 0,
			fHslider2: 0.0,
			iRec3: [0;2],
			iTempPerm1: 0,
			fSampleRate: 0,
			fConst1: 0.0,
			fConst3: 0.0,
			fRec2: [0.0;2],
			fConst4: 0.0,
			fHslider3: 0.0,
			fRec4: [0.0;2],
			fConst5: 0.0,
			fTempPerm2: 0.0,
			fRec6: [0.0;2],
			fHslider4: 0.0,
			fVslider0: 0.0,
			fRec7: [0.0;2],
			fConst6: 0.0,
			fVslider1: 0.0,
			fRec8: [0.0;2],
			fVslider2: 0.0,
			fVslider3: 0.0,
			fRec9: [0.0;2],
			fHslider5: 0.0,
			fRec5: [0.0;2],
			fHslider6: 0.0,
			fVec3: [0.0;2],
			fRec15: [0.0;2],
			fRec16: [0.0;2],
			fConst7: 0.0,
			fHslider7: 0.0,
			fVec4: [0.0;2],
			fRec17: [0.0;2],
			fRec18: [0.0;2],
			iRec19: [0;2],
			fHslider8: 0.0,
			fRec20: [0.0;2],
			fEntry0: 0.0,
			fCheckbox0: 0.0,
			fHslider9: 0.0,
			fVec5: [0.0;2],
			fRec21: [0.0;2],
			fRec22: [0.0;2],
			fTempPerm3: 0.0,
			iTempPerm4: 0,
			fHslider10: 0.0,
			fRec28: [0.0;2],
			fEntry1: 0.0,
			fHslider11: 0.0,
			fVec6: [0.0;2],
			fRec29: [0.0;2],
			fRec30: [0.0;2],
			fTempPerm5: 0.0,
			fTempPerm6: 0.0,
			fConst8: 0.0,
			fTempPerm7: 0.0,
			fRec33: [0.0;2],
			fRec32: [0.0;2],
			fTempPerm8: 0.0,
			fVec7: [0.0;2],
			fRec31: [0.0;2],
			fTempPerm9: 0.0,
			fHslider12: 0.0,
			fVec8: [0.0;2],
			fRec34: [0.0;2],
			fRec35: [0.0;2],
			fTempPerm10: 0.0,
			fTempPerm11: 0.0,
			fTempPerm12: 0.0,
			fTempPerm13: 0.0,
			fTempPerm14: 0.0,
			fTempPerm15: 0.0,
			fHslider13: 0.0,
			fVec9: [0.0;2],
			fRec36: [0.0;2],
			fRec37: [0.0;2],
			fTempPerm16: 0.0,
			fTempPerm17: 0.0,
			fTempPerm18: 0.0,
			fTempPerm19: 0.0,
			fTempPerm20: 0.0,
			fRec23: [0.0;2],
			fTempPerm21: 0.0,
			fTempPerm22: 0.0,
			fRec24: [0.0;2],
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
			fRec38: [0.0;2],
			fTempPerm33: 0.0,
			fTempPerm34: 0.0,
			fRec39: [0.0;2],
			fTempPerm35: 0.0,
			fTempPerm36: 0.0,
			fTempPerm37: 0.0,
			fTempPerm38: 0.0,
			fTempPerm39: 0.0,
			fTempPerm40: 0.0,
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
			fRec43: [0.0;2],
			fTempPerm72: 0.0,
			fTempPerm73: 0.0,
			fRec44: [0.0;2],
			fTempPerm74: 0.0,
			fTempPerm75: 0.0,
			fRec45: [0.0;2],
			fTempPerm76: 0.0,
			fTempPerm77: 0.0,
			fRec46: [0.0;2],
			fTempPerm78: 0.0,
			fTempPerm79: 0.0,
			fTempPerm80: 0.0,
			fTempPerm81: 0.0,
			fRec47: [0.0;2],
			fTempPerm82: 0.0,
			fTempPerm83: 0.0,
			fTempPerm84: 0.0,
			fTempPerm85: 0.0,
			fRec48: [0.0;2],
			fTempPerm86: 0.0,
			fTempPerm87: 0.0,
			fTempPerm88: 0.0,
			fTempPerm89: 0.0,
			fRec49: [0.0;2],
			fTempPerm90: 0.0,
			fTempPerm91: 0.0,
			fTempPerm92: 0.0,
			fTempPerm93: 0.0,
			fRec50: [0.0;2],
			fRec51: [0.0;2],
			fRec52: [0.0;2],
			fRec53: [0.0;2],
			fRec54: [0.0;2],
			fTempPerm94: 0.0,
			fTempPerm95: 0.0,
			fRec55: [0.0;2],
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
			fTempPerm111: 0.0,
			fTempPerm112: 0.0,
			fTempPerm113: 0.0,
			fTempPerm114: 0.0,
			fTempPerm115: 0.0,
			fTempPerm116: 0.0,
			fTempPerm117: 0.0,
			fTempPerm118: 0.0,
			fTempPerm119: 0.0,
			fRec57: [0.0;2],
			fTempPerm120: 0.0,
			fTempPerm121: 0.0,
			fRec58: [0.0;2],
			fTempPerm122: 0.0,
			fTempPerm123: 0.0,
			fRec59: [0.0;2],
			fTempPerm124: 0.0,
			fTempPerm125: 0.0,
			fRec60: [0.0;2],
			fTempPerm126: 0.0,
			fTempPerm127: 0.0,
			fRec61: [0.0;2],
			fTempPerm128: 0.0,
			fTempPerm129: 0.0,
			fTempPerm130: 0.0,
			fRec62: [0.0;2],
			fTempPerm131: 0.0,
			fTempPerm132: 0.0,
			fTempPerm133: 0.0,
			fRec63: [0.0;2],
			fTempPerm134: 0.0,
			fTempPerm135: 0.0,
			fTempPerm136: 0.0,
			fRec64: [0.0;2],
			fRec65: [0.0;2],
			fRec66: [0.0;2],
			fRec67: [0.0;2],
			fTempPerm137: 0.0,
			fTempPerm138: 0.0,
			fRec68: [0.0;2],
			fRec69: [0.0;2],
			fTempPerm139: 0.0,
			fTempPerm140: 0.0,
			fTempPerm141: 0.0,
			fConst9: 0.0,
			fTempPerm142: 0.0,
			fConst10: 0.0,
			fTempPerm143: 0.0,
			fTempPerm144: 0.0,
			fTempPerm145: 0.0,
			fRec71: [0.0;2],
			fTempPerm146: 0.0,
			fTempPerm147: 0.0,
			fRec72: [0.0;2],
			fTempPerm148: 0.0,
			fTempPerm149: 0.0,
			fTempPerm150: 0.0,
			fTempPerm151: 0.0,
			fTempPerm152: 0.0,
			fTempPerm153: 0.0,
			fTempPerm154: 0.0,
			fRec76: [0.0;2],
			fTempPerm155: 0.0,
			fTempPerm156: 0.0,
			fRec77: [0.0;2],
			fTempPerm157: 0.0,
			fTempPerm158: 0.0,
			fTempPerm159: 0.0,
			fTempPerm160: 0.0,
			fTempPerm161: 0.0,
			fRec10: [0.0;2],
			fRec11: [0.0;2],
			fRec12: [0.0;2],
			fRec13: [0.0;2],
			fHslider14: 0.0,
		}
	}
	fn metadata(&self, m: &mut dyn Meta) { 
		m.declare("basics.lib/name", r"Faust Basic Element Library");
		m.declare("basics.lib/sAndH:author", r"Romain Michon");
		m.declare("basics.lib/tabulateNd", r"Copyright (C) 2023 Bart Brouns <bart@magnetophon.nl>");
		m.declare("basics.lib/version", r"1.12.0");
		m.declare("compile_options", r"-lang rust -ct 1 -cn VoiceDsp -es 1 -mcd 16 -mdd 1024 -mdy 33 -single -ftz 0");
		m.declare("core.lib/name", r"abdication-core");
		m.declare("core.lib/version", r"0.1");
		m.declare("filename", r"plugin-voice.dsp");
		m.declare("filters.lib/lowpass0_highpass1", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/lowpass0_highpass1:author", r"Julius O. Smith III");
		m.declare("filters.lib/lowpass:author", r"Julius O. Smith III");
		m.declare("filters.lib/lowpass:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/lowpass:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/name", r"Faust Filters Library");
		m.declare("filters.lib/pole:author", r"Julius O. Smith III");
		m.declare("filters.lib/pole:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/pole:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/tf1:author", r"Julius O. Smith III");
		m.declare("filters.lib/tf1:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/tf1:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/tf1s:author", r"Julius O. Smith III");
		m.declare("filters.lib/tf1s:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/tf1s:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/version", r"1.3.0");
		m.declare("maths.lib/author", r"GRAME");
		m.declare("maths.lib/copyright", r"GRAME");
		m.declare("maths.lib/license", r"LGPL with exception");
		m.declare("maths.lib/name", r"Faust Math Library");
		m.declare("maths.lib/version", r"2.7.0");
		m.declare("name", r"plugin-voice");
		m.declare("noises.lib/name", r"Faust Noise Generator Library");
		m.declare("noises.lib/version", r"1.4.0");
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
		return 4;
	}
	fn get_num_outputs(&self) -> i32 {
		return 7;
	}
	
	fn class_init(sample_rate: i32) {
	}
	fn instance_reset_params(&mut self) {
		self.fButton0 = 0.0;
		self.fHslider0 = 0.0;
		self.fHslider1 = 64.0;
		self.fHslider2 = 0.0;
		self.fHslider3 = 1.0;
		self.fHslider4 = -0.6;
		self.fVslider0 = 0.5;
		self.fVslider1 = 0.005;
		self.fVslider2 = 0.6;
		self.fVslider3 = 0.4;
		self.fHslider5 = 0.6;
		self.fHslider6 = 1e+01;
		self.fHslider7 = 0.0;
		self.fHslider8 = 1.0;
		self.fEntry0 = 0.0;
		self.fCheckbox0 = 0.0;
		self.fHslider9 = 0.0;
		self.fHslider10 = 0.0;
		self.fEntry1 = 0.0;
		self.fHslider11 = 0.8;
		self.fHslider12 = 1.2e+03;
		self.fHslider13 = 0.0;
		self.fHslider14 = 0.8;
	}
	fn instance_clear(&mut self) {
		for l0 in 0..2 {
			self.fVec0[l0 as usize] = 0.0;
		}
		for l1 in 0..2 {
			self.iVec1[l1 as usize] = 0;
		}
		for l2 in 0..2 {
			self.fVec2[l2 as usize] = 0.0;
		}
		for l3 in 0..2 {
			self.fRec0[l3 as usize] = 0.0;
		}
		for l4 in 0..2 {
			self.fRec1[l4 as usize] = 0.0;
		}
		self.iTempPerm0 = 0;
		for l5 in 0..2 {
			self.iRec3[l5 as usize] = 0;
		}
		self.iTempPerm1 = 0;
		for l6 in 0..2 {
			self.fRec2[l6 as usize] = 0.0;
		}
		for l7 in 0..2 {
			self.fRec4[l7 as usize] = 0.0;
		}
		self.fTempPerm2 = 0.0;
		for l8 in 0..2 {
			self.fRec6[l8 as usize] = 0.0;
		}
		for l9 in 0..2 {
			self.fRec7[l9 as usize] = 0.0;
		}
		for l10 in 0..2 {
			self.fRec8[l10 as usize] = 0.0;
		}
		for l11 in 0..2 {
			self.fRec9[l11 as usize] = 0.0;
		}
		for l12 in 0..2 {
			self.fRec5[l12 as usize] = 0.0;
		}
		for l13 in 0..2 {
			self.fVec3[l13 as usize] = 0.0;
		}
		for l14 in 0..2 {
			self.fRec15[l14 as usize] = 0.0;
		}
		for l15 in 0..2 {
			self.fRec16[l15 as usize] = 0.0;
		}
		for l16 in 0..2 {
			self.fVec4[l16 as usize] = 0.0;
		}
		for l17 in 0..2 {
			self.fRec17[l17 as usize] = 0.0;
		}
		for l18 in 0..2 {
			self.fRec18[l18 as usize] = 0.0;
		}
		for l19 in 0..2 {
			self.iRec19[l19 as usize] = 0;
		}
		for l20 in 0..2 {
			self.fRec20[l20 as usize] = 0.0;
		}
		for l21 in 0..2 {
			self.fVec5[l21 as usize] = 0.0;
		}
		for l22 in 0..2 {
			self.fRec21[l22 as usize] = 0.0;
		}
		for l23 in 0..2 {
			self.fRec22[l23 as usize] = 0.0;
		}
		self.fTempPerm3 = 0.0;
		self.iTempPerm4 = 0;
		for l24 in 0..2 {
			self.fRec28[l24 as usize] = 0.0;
		}
		for l25 in 0..2 {
			self.fVec6[l25 as usize] = 0.0;
		}
		for l26 in 0..2 {
			self.fRec29[l26 as usize] = 0.0;
		}
		for l27 in 0..2 {
			self.fRec30[l27 as usize] = 0.0;
		}
		self.fTempPerm5 = 0.0;
		self.fTempPerm6 = 0.0;
		self.fTempPerm7 = 0.0;
		for l28 in 0..2 {
			self.fRec33[l28 as usize] = 0.0;
		}
		for l29 in 0..2 {
			self.fRec32[l29 as usize] = 0.0;
		}
		self.fTempPerm8 = 0.0;
		for l30 in 0..2 {
			self.fVec7[l30 as usize] = 0.0;
		}
		for l31 in 0..2 {
			self.fRec31[l31 as usize] = 0.0;
		}
		self.fTempPerm9 = 0.0;
		for l32 in 0..2 {
			self.fVec8[l32 as usize] = 0.0;
		}
		for l33 in 0..2 {
			self.fRec34[l33 as usize] = 0.0;
		}
		for l34 in 0..2 {
			self.fRec35[l34 as usize] = 0.0;
		}
		self.fTempPerm10 = 0.0;
		self.fTempPerm11 = 0.0;
		self.fTempPerm12 = 0.0;
		self.fTempPerm13 = 0.0;
		self.fTempPerm14 = 0.0;
		self.fTempPerm15 = 0.0;
		for l35 in 0..2 {
			self.fVec9[l35 as usize] = 0.0;
		}
		for l36 in 0..2 {
			self.fRec36[l36 as usize] = 0.0;
		}
		for l37 in 0..2 {
			self.fRec37[l37 as usize] = 0.0;
		}
		self.fTempPerm16 = 0.0;
		self.fTempPerm17 = 0.0;
		self.fTempPerm18 = 0.0;
		self.fTempPerm19 = 0.0;
		self.fTempPerm20 = 0.0;
		for l38 in 0..2 {
			self.fRec23[l38 as usize] = 0.0;
		}
		self.fTempPerm21 = 0.0;
		self.fTempPerm22 = 0.0;
		for l39 in 0..2 {
			self.fRec24[l39 as usize] = 0.0;
		}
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
		for l40 in 0..2 {
			self.fRec38[l40 as usize] = 0.0;
		}
		self.fTempPerm33 = 0.0;
		self.fTempPerm34 = 0.0;
		for l41 in 0..2 {
			self.fRec39[l41 as usize] = 0.0;
		}
		self.fTempPerm35 = 0.0;
		self.fTempPerm36 = 0.0;
		self.fTempPerm37 = 0.0;
		self.fTempPerm38 = 0.0;
		self.fTempPerm39 = 0.0;
		self.fTempPerm40 = 0.0;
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
		for l42 in 0..2 {
			self.fRec43[l42 as usize] = 0.0;
		}
		self.fTempPerm72 = 0.0;
		self.fTempPerm73 = 0.0;
		for l43 in 0..2 {
			self.fRec44[l43 as usize] = 0.0;
		}
		self.fTempPerm74 = 0.0;
		self.fTempPerm75 = 0.0;
		for l44 in 0..2 {
			self.fRec45[l44 as usize] = 0.0;
		}
		self.fTempPerm76 = 0.0;
		self.fTempPerm77 = 0.0;
		for l45 in 0..2 {
			self.fRec46[l45 as usize] = 0.0;
		}
		self.fTempPerm78 = 0.0;
		self.fTempPerm79 = 0.0;
		self.fTempPerm80 = 0.0;
		self.fTempPerm81 = 0.0;
		for l46 in 0..2 {
			self.fRec47[l46 as usize] = 0.0;
		}
		self.fTempPerm82 = 0.0;
		self.fTempPerm83 = 0.0;
		self.fTempPerm84 = 0.0;
		self.fTempPerm85 = 0.0;
		for l47 in 0..2 {
			self.fRec48[l47 as usize] = 0.0;
		}
		self.fTempPerm86 = 0.0;
		self.fTempPerm87 = 0.0;
		self.fTempPerm88 = 0.0;
		self.fTempPerm89 = 0.0;
		for l48 in 0..2 {
			self.fRec49[l48 as usize] = 0.0;
		}
		self.fTempPerm90 = 0.0;
		self.fTempPerm91 = 0.0;
		self.fTempPerm92 = 0.0;
		self.fTempPerm93 = 0.0;
		for l49 in 0..2 {
			self.fRec50[l49 as usize] = 0.0;
		}
		for l50 in 0..2 {
			self.fRec51[l50 as usize] = 0.0;
		}
		for l51 in 0..2 {
			self.fRec52[l51 as usize] = 0.0;
		}
		for l52 in 0..2 {
			self.fRec53[l52 as usize] = 0.0;
		}
		for l53 in 0..2 {
			self.fRec54[l53 as usize] = 0.0;
		}
		self.fTempPerm94 = 0.0;
		self.fTempPerm95 = 0.0;
		for l54 in 0..2 {
			self.fRec55[l54 as usize] = 0.0;
		}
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
		self.fTempPerm111 = 0.0;
		self.fTempPerm112 = 0.0;
		self.fTempPerm113 = 0.0;
		self.fTempPerm114 = 0.0;
		self.fTempPerm115 = 0.0;
		self.fTempPerm116 = 0.0;
		self.fTempPerm117 = 0.0;
		self.fTempPerm118 = 0.0;
		self.fTempPerm119 = 0.0;
		for l55 in 0..2 {
			self.fRec57[l55 as usize] = 0.0;
		}
		self.fTempPerm120 = 0.0;
		self.fTempPerm121 = 0.0;
		for l56 in 0..2 {
			self.fRec58[l56 as usize] = 0.0;
		}
		self.fTempPerm122 = 0.0;
		self.fTempPerm123 = 0.0;
		for l57 in 0..2 {
			self.fRec59[l57 as usize] = 0.0;
		}
		self.fTempPerm124 = 0.0;
		self.fTempPerm125 = 0.0;
		for l58 in 0..2 {
			self.fRec60[l58 as usize] = 0.0;
		}
		self.fTempPerm126 = 0.0;
		self.fTempPerm127 = 0.0;
		for l59 in 0..2 {
			self.fRec61[l59 as usize] = 0.0;
		}
		self.fTempPerm128 = 0.0;
		self.fTempPerm129 = 0.0;
		self.fTempPerm130 = 0.0;
		for l60 in 0..2 {
			self.fRec62[l60 as usize] = 0.0;
		}
		self.fTempPerm131 = 0.0;
		self.fTempPerm132 = 0.0;
		self.fTempPerm133 = 0.0;
		for l61 in 0..2 {
			self.fRec63[l61 as usize] = 0.0;
		}
		self.fTempPerm134 = 0.0;
		self.fTempPerm135 = 0.0;
		self.fTempPerm136 = 0.0;
		for l62 in 0..2 {
			self.fRec64[l62 as usize] = 0.0;
		}
		for l63 in 0..2 {
			self.fRec65[l63 as usize] = 0.0;
		}
		for l64 in 0..2 {
			self.fRec66[l64 as usize] = 0.0;
		}
		for l65 in 0..2 {
			self.fRec67[l65 as usize] = 0.0;
		}
		self.fTempPerm137 = 0.0;
		self.fTempPerm138 = 0.0;
		for l66 in 0..2 {
			self.fRec68[l66 as usize] = 0.0;
		}
		for l67 in 0..2 {
			self.fRec69[l67 as usize] = 0.0;
		}
		self.fTempPerm139 = 0.0;
		self.fTempPerm140 = 0.0;
		self.fTempPerm141 = 0.0;
		self.fTempPerm142 = 0.0;
		self.fTempPerm143 = 0.0;
		self.fTempPerm144 = 0.0;
		self.fTempPerm145 = 0.0;
		for l68 in 0..2 {
			self.fRec71[l68 as usize] = 0.0;
		}
		self.fTempPerm146 = 0.0;
		self.fTempPerm147 = 0.0;
		for l69 in 0..2 {
			self.fRec72[l69 as usize] = 0.0;
		}
		self.fTempPerm148 = 0.0;
		self.fTempPerm149 = 0.0;
		self.fTempPerm150 = 0.0;
		self.fTempPerm151 = 0.0;
		self.fTempPerm152 = 0.0;
		self.fTempPerm153 = 0.0;
		self.fTempPerm154 = 0.0;
		for l70 in 0..2 {
			self.fRec76[l70 as usize] = 0.0;
		}
		self.fTempPerm155 = 0.0;
		self.fTempPerm156 = 0.0;
		for l71 in 0..2 {
			self.fRec77[l71 as usize] = 0.0;
		}
		self.fTempPerm157 = 0.0;
		self.fTempPerm158 = 0.0;
		self.fTempPerm159 = 0.0;
		self.fTempPerm160 = 0.0;
		self.fTempPerm161 = 0.0;
		for l72 in 0..2 {
			self.fRec10[l72 as usize] = 0.0;
		}
		for l73 in 0..2 {
			self.fRec11[l73 as usize] = 0.0;
		}
		for l74 in 0..2 {
			self.fRec12[l74 as usize] = 0.0;
		}
		for l75 in 0..2 {
			self.fRec13[l75 as usize] = 0.0;
		}
	}
	fn instance_constants(&mut self, sample_rate: i32) {
		self.fSampleRate = sample_rate;
		let mut fConst0: F32 = F32::min(1.92e+05, F32::max(1.0, (self.fSampleRate) as F32));
		self.fConst1 = F32::exp(-(157.07964 / fConst0));
		let mut fConst2: F32 = 1.0 - self.fConst1;
		self.fConst3 = 4.656613e-10 * F32::sqrt(3.0 * ((self.fConst1 + 1.0) / fConst2));
		self.fConst4 = 1.0 - 44.1 / fConst0;
		self.fConst5 = 0.11626748 * fConst2;
		self.fConst6 = 1.0 / fConst0;
		self.fConst7 = 3.1415927 / fConst0;
		self.fConst8 = 0.45 * fConst0;
		self.fConst9 = F32::tanh(0.15);
		self.fConst10 = 0.5882353 / (1.0 - VoiceDsp_faustpower2_f(self.fConst9));
	}
	fn instance_init(&mut self, sample_rate: i32) {
		self.instance_constants(sample_rate);
		self.instance_reset_params();
		self.instance_clear();
	}
	fn init(&mut self, sample_rate: i32) {
		VoiceDsp::class_init(sample_rate);
		self.instance_init(sample_rate);
	}
	
	fn build_user_interface(&self, ui_interface: &mut dyn UI<Self::T>) {
		Self::build_user_interface_static(ui_interface);
	}
	
	fn build_user_interface_static(ui_interface: &mut dyn UI<Self::T>) {
		ui_interface.open_vertical_box("plugin-voice");
		ui_interface.declare(None, "0.5", "");
		ui_interface.open_horizontal_box("Vintage");
		ui_interface.declare(Some(ParamIndex(0)), "1", "");
		ui_interface.add_horizontal_slider("Amount", ParamIndex(0), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "10", "");
		ui_interface.open_horizontal_box("Perform");
		ui_interface.declare(Some(ParamIndex(1)), "5", "");
		ui_interface.declare(Some(ParamIndex(1)), "style", "menu{'2 Semitones':0;'Octave':1;'Cutoff 50%':2;'Resonance 50%':3;'Filter B 50%':4}");
		ui_interface.add_num_entry("Bend Mode", ParamIndex(1), 0.0, 0.0, 4.0, 1.0);
		ui_interface.close_box();
		ui_interface.declare(None, "13", "");
		ui_interface.open_horizontal_box("Settings");
		ui_interface.declare(Some(ParamIndex(2)), "1", "");
		ui_interface.add_horizontal_slider("Vintage Noise", ParamIndex(2), 1.0, 0.0, 1.0, 0.01);
		ui_interface.declare(Some(ParamIndex(3)), "2", "");
		ui_interface.add_horizontal_slider("Heat", ParamIndex(3), 1.0, 0.0, 2.0, 0.01);
		ui_interface.close_box();
		ui_interface.declare(None, "8", "");
		ui_interface.open_horizontal_box("Filter");
		ui_interface.declare(Some(ParamIndex(4)), "0", "");
		ui_interface.declare(Some(ParamIndex(4)), "style", "menu{'SVF':0;'Ladder':1;'101':2;'Peak':3}");
		ui_interface.add_num_entry("Type", ParamIndex(4), 0.0, 0.0, 3.0, 1.0);
		ui_interface.declare(Some(ParamIndex(5)), "1", "");
		ui_interface.declare(Some(ParamIndex(5)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(5)), "unit", "Hz");
		ui_interface.add_horizontal_slider("Cutoff", ParamIndex(5), 1.2e+03, 2e+01, 1.8e+04, 1.0);
		ui_interface.declare(Some(ParamIndex(6)), "2", "");
		ui_interface.add_horizontal_slider("Resonance", ParamIndex(6), 0.8, 0.5, 6.0, 0.01);
		ui_interface.declare(Some(ParamIndex(7)), "3", "");
		ui_interface.add_horizontal_slider("A", ParamIndex(7), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(8)), "4", "");
		ui_interface.add_horizontal_slider("B", ParamIndex(8), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(9)), "5", "");
		ui_interface.add_check_button("4-Pole", ParamIndex(9));
		ui_interface.declare(Some(ParamIndex(10)), "8", "");
		ui_interface.declare(Some(ParamIndex(10)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(10)), "style", "hpf");
		ui_interface.declare(Some(ParamIndex(10)), "unit", "Hz");
		ui_interface.add_horizontal_slider("HPF", ParamIndex(10), 1e+01, 1e+01, 8e+03, 1.0);
		ui_interface.declare(Some(ParamIndex(11)), "9", "");
		ui_interface.add_horizontal_slider("HPF Peak", ParamIndex(11), 0.0, 0.0, 1.0, 0.01);
		ui_interface.close_box();
		ui_interface.declare(None, "9", "");
		ui_interface.open_horizontal_box("Env A");
		ui_interface.declare(Some(ParamIndex(12)), "1", "");
		ui_interface.declare(Some(ParamIndex(12)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(12)), "unit", "s");
		ui_interface.add_vertical_slider("Attack", ParamIndex(12), 0.005, 0.001, 1e+01, 0.001);
		ui_interface.declare(Some(ParamIndex(13)), "2", "");
		ui_interface.declare(Some(ParamIndex(13)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(13)), "unit", "s");
		ui_interface.add_vertical_slider("Decay", ParamIndex(13), 0.4, 0.001, 1e+01, 0.001);
		ui_interface.declare(Some(ParamIndex(14)), "3", "");
		ui_interface.add_vertical_slider("Sustain", ParamIndex(14), 0.6, 0.0, 1.0, 0.01);
		ui_interface.declare(Some(ParamIndex(15)), "4", "");
		ui_interface.declare(Some(ParamIndex(15)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(15)), "unit", "s");
		ui_interface.add_vertical_slider("Release", ParamIndex(15), 0.5, 0.001, 1e+01, 0.001);
		ui_interface.declare(Some(ParamIndex(16)), "5", "");
		ui_interface.add_horizontal_slider("Attack Curve", ParamIndex(16), 0.6, -1.0, 1.0, 0.01);
		ui_interface.declare(Some(ParamIndex(17)), "6", "");
		ui_interface.add_horizontal_slider("DR Curve", ParamIndex(17), -0.6, -1.0, 1.0, 0.01);
		ui_interface.close_box();
		ui_interface.declare(Some(ParamIndex(18)), "hidden", "1");
		ui_interface.declare(Some(ParamIndex(18)), "midi", "pitchwheel");
		ui_interface.add_horizontal_slider("bend", ParamIndex(18), 0.0, -1.0, 1.0, 0.0001);
		ui_interface.add_horizontal_slider("gain", ParamIndex(19), 0.8, 0.0, 1.0, 0.01);
		ui_interface.add_button("gate", ParamIndex(20));
		ui_interface.add_horizontal_slider("ramp", ParamIndex(21), 64.0, 1.0, 4096.0, 1.0);
		ui_interface.add_horizontal_slider("slot", ParamIndex(22), 0.0, 0.0, 64.0, 1.0);
		ui_interface.close_box();
	}
	
	fn get_param(&self, param: ParamIndex) -> Option<Self::T> {
		match param.0 {
			20 => Some(self.fButton0),
			9 => Some(self.fCheckbox0),
			4 => Some(self.fEntry0),
			1 => Some(self.fEntry1),
			0 => Some(self.fHslider0),
			21 => Some(self.fHslider1),
			18 => Some(self.fHslider10),
			6 => Some(self.fHslider11),
			5 => Some(self.fHslider12),
			8 => Some(self.fHslider13),
			19 => Some(self.fHslider14),
			22 => Some(self.fHslider2),
			2 => Some(self.fHslider3),
			17 => Some(self.fHslider4),
			16 => Some(self.fHslider5),
			10 => Some(self.fHslider6),
			11 => Some(self.fHslider7),
			3 => Some(self.fHslider8),
			7 => Some(self.fHslider9),
			15 => Some(self.fVslider0),
			12 => Some(self.fVslider1),
			14 => Some(self.fVslider2),
			13 => Some(self.fVslider3),
			_ => None,
		}
	}
	
	fn set_param(&mut self, param: ParamIndex, value: Self::T) {
		match param.0 {
			20 => { self.fButton0 = value }
			9 => { self.fCheckbox0 = value }
			4 => { self.fEntry0 = value }
			1 => { self.fEntry1 = value }
			0 => { self.fHslider0 = value }
			21 => { self.fHslider1 = value }
			18 => { self.fHslider10 = value }
			6 => { self.fHslider11 = value }
			5 => { self.fHslider12 = value }
			8 => { self.fHslider13 = value }
			19 => { self.fHslider14 = value }
			22 => { self.fHslider2 = value }
			2 => { self.fHslider3 = value }
			17 => { self.fHslider4 = value }
			16 => { self.fHslider5 = value }
			10 => { self.fHslider6 = value }
			11 => { self.fHslider7 = value }
			3 => { self.fHslider8 = value }
			7 => { self.fHslider9 = value }
			15 => { self.fVslider0 = value }
			12 => { self.fVslider1 = value }
			14 => { self.fVslider2 = value }
			13 => { self.fVslider3 = value }
			_ => {}
		}
	}
	
	fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut[&mut[Self::T]]) {
		let (inputs0, inputs1, inputs2, inputs3) = if let [inputs0, inputs1, inputs2, inputs3, ..] = inputs {
			let inputs0 = inputs0[..count as usize].iter();
			let inputs1 = inputs1[..count as usize].iter();
			let inputs2 = inputs2[..count as usize].iter();
			let inputs3 = inputs3[..count as usize].iter();
			(inputs0, inputs1, inputs2, inputs3)
		} else {
			panic!("wrong number of inputs");
		};
		let (outputs0, outputs1, outputs2, outputs3, outputs4, outputs5, outputs6) = if let [outputs0, outputs1, outputs2, outputs3, outputs4, outputs5, outputs6, ..] = outputs {
			let outputs0 = outputs0[..count as usize].iter_mut();
			let outputs1 = outputs1[..count as usize].iter_mut();
			let outputs2 = outputs2[..count as usize].iter_mut();
			let outputs3 = outputs3[..count as usize].iter_mut();
			let outputs4 = outputs4[..count as usize].iter_mut();
			let outputs5 = outputs5[..count as usize].iter_mut();
			let outputs6 = outputs6[..count as usize].iter_mut();
			(outputs0, outputs1, outputs2, outputs3, outputs4, outputs5, outputs6)
		} else {
			panic!("wrong number of outputs");
		};
		let mut fSlow0: F32 = self.fButton0;
		let mut fSlow1: F32 = self.fHslider0;
		let mut fSlow2: F32 = self.fHslider1;
		let mut iTemp5: i32 = self.iTempPerm0;
		let mut fSlow3: F32 = self.fHslider2;
		let mut iSlow4: i32 = (521.0 * fSlow3 + 5e+03) as i32;
		let mut iTemp6: i32 = self.iTempPerm1;
		let mut fSlow5: F32 = self.fHslider3;
		let mut fTemp9: F32 = self.fTempPerm2;
		let mut iSlow6: i32 = (fSlow0) as i32;
		let mut fSlow7: F32 = self.fHslider4;
		let mut fSlow8: F32 = 12.9898 * fSlow3;
		let mut fSlow9: F32 = 43758.547 * F32::sin(fSlow8 + 7901.533);
		let mut fSlow10: F32 = 2.0 * (fSlow9 - F32::floor(fSlow9)) + -1.0;
		let mut fSlow11: F32 = 0.4 * fSlow10;
		let mut fSlow12: F32 = 43758.547 * F32::sin(fSlow8 + 625.864);
		let mut fSlow13: F32 = 43758.547 * F32::sin(fSlow8 + 7979.766);
		let mut fSlow14: F32 = 2.0 * (fSlow13 - F32::floor(fSlow13)) + -1.0;
		let mut fSlow15: F32 = 0.25 * F32::max(-1.0, F32::min(1.0, 1.230915 * (0.5 * (fSlow14 + 2.0 * (fSlow12 - F32::floor(fSlow12)) + -1.0) - fSlow11)));
		let mut fSlow16: F32 = self.fVslider0;
		let mut fSlow17: F32 = 1.0 - fSlow0;
		let mut fSlow18: F32 = 43758.547 * F32::sin(fSlow8 + 469.398);
		let mut fSlow19: F32 = 0.25 * F32::max(-1.0, F32::min(1.0, 1.1952286 * (0.6 * fSlow14 + 0.5 * (2.0 * (fSlow18 - F32::floor(fSlow18)) + -1.0) - 0.3 * fSlow10)));
		let mut fSlow20: F32 = self.fVslider1;
		let mut fSlow21: F32 = self.fVslider2;
		let mut fSlow22: F32 = if (fSlow21 >= 1.0) as i32 != 0 {fSlow7} else {-fSlow7};
		let mut fSlow23: F32 = 5.0 * fSlow22;
		let mut iSlow24: i32 = (F32::abs(fSlow23) < 0.001) as i32;
		let mut fSlow25: F32 = 1.0 - F32::exp(-fSlow23);
		let mut fSlow26: F32 = 43758.547 * F32::sin(fSlow8 + 547.631);
		let mut fSlow27: F32 = 0.25 * F32::max(-1.0, F32::min(1.0, 1.230915 * (0.5 * (fSlow14 + 2.0 * (fSlow26 - F32::floor(fSlow26)) + -1.0) - fSlow11)));
		let mut fSlow28: F32 = self.fVslider3;
		let mut fSlow29: F32 = fSlow21 + -1.0;
		let mut fSlow30: F32 = self.fHslider5;
		let mut fSlow31: F32 = self.fHslider6;
		let mut fSlow32: F32 = self.fHslider7;
		let mut fSlow33: F32 = self.fHslider8;
		let mut fSlow34: F32 = self.fEntry0;
		let mut iSlow35: i32 = (fSlow34 == 3.0) as i32;
		let mut fSlow36: F32 = (iSlow35) as F32;
		let mut iSlow37: i32 = (fSlow36 != 0.0) as i32;
		let mut fSlow38: F32 = self.fCheckbox0;
		let mut iSlow39: i32 = (fSlow38) as i32;
		let mut fSlow40: F32 = self.fHslider9;
		let mut iSlow41: i32 = (fSlow34 == 0.0) as i32;
		let mut fSlow42: F32 = (iSlow41) as F32;
		let mut iSlow43: i32 = (fSlow42 != 0.0) as i32;
		let mut iSlow44: i32 = (fSlow34 == 2.0) as i32;
		let mut fSlow45: F32 = (iSlow44) as F32;
		let mut iSlow46: i32 = (fSlow45 != 0.0) as i32;
		let mut iSlow47: i32 = (fSlow34 == 1.0) as i32;
		let mut fSlow48: F32 = (iSlow47) as F32;
		let mut iSlow49: i32 = (fSlow48 != 0.0) as i32;
		let mut fTemp33: F32 = self.fTempPerm3;
		let mut iTemp34: i32 = self.iTempPerm4;
		let mut fSlow50: F32 = self.fHslider10;
		let mut fSlow51: F32 = self.fEntry1;
		let mut fSlow52: F32 = 0.5 * ((fSlow51 == 3.0) as i32) as u32 as F32;
		let mut fSlow53: F32 = self.fHslider11;
		let mut fTemp37: F32 = self.fTempPerm5;
		let mut fTemp38: F32 = self.fTempPerm6;
		let mut fSlow54: F32 = 0.5 * ((fSlow51 == 2.0) as i32) as u32 as F32;
		let mut fSlow55: F32 = 43758.547 * F32::sin(fSlow8 + 391.165);
		let mut fSlow56: F32 = 0.1 * F32::max(-1.0, F32::min(1.0, 1.7149858 * (0.3 * fSlow14 + 0.5 * (2.0 * (fSlow55 - F32::floor(fSlow55)) + -1.0)))) + 0.2;
		let mut fSlow57: F32 = 1.0 / F32::tan(self.fConst7 * F32::max(1.0, fSlow56));
		let mut fSlow58: F32 = 1.0 - fSlow57;
		let mut fSlow59: F32 = self.fConst6 * F32::max(fSlow56, 0.0);
		let mut fTemp39: F32 = self.fTempPerm7;
		let mut fTemp40: F32 = self.fTempPerm8;
		let mut fSlow60: F32 = 1.0 / (fSlow57 + 1.0);
		let mut fSlow61: F32 = 43758.547 * F32::sin(fSlow8 + 312.932);
		let mut fSlow62: F32 = 0.25 * F32::max(-1.0, F32::min(1.0, 1.1396058 * (0.6 * fSlow10 + 0.5 * (2.0 * (fSlow61 - F32::floor(fSlow61)) + -1.0) - 0.4 * fSlow14)));
		let mut fTemp41: F32 = self.fTempPerm9;
		let mut fSlow63: F32 = self.fHslider12;
		let mut fTemp44: F32 = self.fTempPerm10;
		let mut fTemp45: F32 = self.fTempPerm11;
		let mut fTemp46: F32 = self.fTempPerm12;
		let mut fTemp47: F32 = self.fTempPerm13;
		let mut fTemp48: F32 = self.fTempPerm14;
		let mut fTemp49: F32 = self.fTempPerm15;
		let mut fSlow64: F32 = 0.5 * ((fSlow51 == 4.0) as i32) as u32 as F32;
		let mut fSlow65: F32 = self.fHslider13;
		let mut fTemp52: F32 = self.fTempPerm16;
		let mut fTemp53: F32 = self.fTempPerm17;
		let mut fTemp54: F32 = self.fTempPerm18;
		let mut fTemp55: F32 = self.fTempPerm19;
		let mut fTemp56: F32 = self.fTempPerm20;
		let mut fTemp57: F32 = self.fTempPerm21;
		let mut fTemp58: F32 = self.fTempPerm22;
		let mut fTemp59: F32 = self.fTempPerm23;
		let mut fTemp60: F32 = self.fTempPerm24;
		let mut fTemp61: F32 = self.fTempPerm25;
		let mut fTemp62: F32 = self.fTempPerm26;
		let mut fTemp63: F32 = self.fTempPerm27;
		let mut iSlow66: i32 = (fSlow38 != 0.0) as i32;
		let mut fTemp64: F32 = self.fTempPerm28;
		let mut fTemp65: F32 = self.fTempPerm29;
		let mut fTemp66: F32 = self.fTempPerm30;
		let mut fTemp67: F32 = self.fTempPerm31;
		let mut fTemp68: F32 = self.fTempPerm32;
		let mut fTemp69: F32 = self.fTempPerm33;
		let mut fTemp70: F32 = self.fTempPerm34;
		let mut fTemp71: F32 = self.fTempPerm35;
		let mut fSlow67: F32 = (iSlow66) as F32;
		let mut fTemp72: F32 = self.fTempPerm36;
		let mut fSlow68: F32 = ((iSlow35 != 0) as i32) as u32 as F32;
		let mut fTemp73: F32 = self.fTempPerm37;
		let mut fTemp74: F32 = self.fTempPerm38;
		let mut fTemp75: F32 = self.fTempPerm39;
		let mut fTemp76: F32 = self.fTempPerm40;
		let mut fTemp77: F32 = self.fTempPerm41;
		let mut fTemp78: F32 = self.fTempPerm42;
		let mut fTemp79: F32 = self.fTempPerm43;
		let mut fTemp80: F32 = self.fTempPerm44;
		let mut fTemp81: F32 = self.fTempPerm45;
		let mut fTemp82: F32 = self.fTempPerm46;
		let mut fTemp83: F32 = self.fTempPerm47;
		let mut fTemp84: F32 = self.fTempPerm48;
		let mut fTemp85: F32 = self.fTempPerm49;
		let mut fTemp86: F32 = self.fTempPerm50;
		let mut fTemp87: F32 = self.fTempPerm51;
		let mut fTemp88: F32 = self.fTempPerm52;
		let mut fTemp89: F32 = self.fTempPerm53;
		let mut fTemp90: F32 = self.fTempPerm54;
		let mut fTemp91: F32 = self.fTempPerm55;
		let mut fTemp92: F32 = self.fTempPerm56;
		let mut fTemp93: F32 = self.fTempPerm57;
		let mut fTemp94: F32 = self.fTempPerm58;
		let mut fTemp95: F32 = self.fTempPerm59;
		let mut fTemp96: F32 = self.fTempPerm60;
		let mut fTemp97: F32 = self.fTempPerm61;
		let mut fTemp98: F32 = self.fTempPerm62;
		let mut fTemp99: F32 = self.fTempPerm63;
		let mut fTemp100: F32 = self.fTempPerm64;
		let mut fTemp101: F32 = self.fTempPerm65;
		let mut fTemp102: F32 = self.fTempPerm66;
		let mut fTemp103: F32 = self.fTempPerm67;
		let mut fTemp104: F32 = self.fTempPerm68;
		let mut fTemp105: F32 = self.fTempPerm69;
		let mut fTemp106: F32 = self.fTempPerm70;
		let mut fTemp107: F32 = self.fTempPerm71;
		let mut fTemp108: F32 = self.fTempPerm72;
		let mut fTemp109: F32 = self.fTempPerm73;
		let mut fTemp110: F32 = self.fTempPerm74;
		let mut fTemp111: F32 = self.fTempPerm75;
		let mut fTemp112: F32 = self.fTempPerm76;
		let mut fTemp113: F32 = self.fTempPerm77;
		let mut fTemp114: F32 = self.fTempPerm78;
		let mut fTemp115: F32 = self.fTempPerm79;
		let mut fTemp116: F32 = self.fTempPerm80;
		let mut fTemp117: F32 = self.fTempPerm81;
		let mut fTemp118: F32 = self.fTempPerm82;
		let mut fTemp119: F32 = self.fTempPerm83;
		let mut fTemp120: F32 = self.fTempPerm84;
		let mut fTemp121: F32 = self.fTempPerm85;
		let mut fTemp122: F32 = self.fTempPerm86;
		let mut fTemp123: F32 = self.fTempPerm87;
		let mut fTemp124: F32 = self.fTempPerm88;
		let mut fTemp125: F32 = self.fTempPerm89;
		let mut fTemp126: F32 = self.fTempPerm90;
		let mut fTemp127: F32 = self.fTempPerm91;
		let mut fTemp128: F32 = self.fTempPerm92;
		let mut fTemp129: F32 = self.fTempPerm93;
		let mut fTemp130: F32 = self.fTempPerm94;
		let mut fTemp131: F32 = self.fTempPerm95;
		let mut fSlow69: F32 = 2.0 * fSlow45;
		let mut fTemp132: F32 = self.fTempPerm96;
		let mut fSlow70: F32 = ((iSlow44 != 0) as i32) as u32 as F32;
		let mut fTemp133: F32 = self.fTempPerm97;
		let mut fTemp134: F32 = self.fTempPerm98;
		let mut fTemp135: F32 = self.fTempPerm99;
		let mut fTemp136: F32 = self.fTempPerm100;
		let mut fTemp137: F32 = self.fTempPerm101;
		let mut fTemp138: F32 = self.fTempPerm102;
		let mut fTemp139: F32 = self.fTempPerm103;
		let mut fTemp140: F32 = self.fTempPerm104;
		let mut fTemp141: F32 = self.fTempPerm105;
		let mut fTemp142: F32 = self.fTempPerm106;
		let mut fTemp143: F32 = self.fTempPerm107;
		let mut fTemp144: F32 = self.fTempPerm108;
		let mut fTemp145: F32 = self.fTempPerm109;
		let mut fTemp146: F32 = self.fTempPerm110;
		let mut fTemp147: F32 = self.fTempPerm111;
		let mut fTemp148: F32 = self.fTempPerm112;
		let mut fTemp149: F32 = self.fTempPerm113;
		let mut fTemp150: F32 = self.fTempPerm114;
		let mut fTemp151: F32 = self.fTempPerm115;
		let mut fTemp152: F32 = self.fTempPerm116;
		let mut fTemp153: F32 = self.fTempPerm117;
		let mut fTemp154: F32 = self.fTempPerm118;
		let mut fTemp155: F32 = self.fTempPerm119;
		let mut fTemp156: F32 = self.fTempPerm120;
		let mut fTemp157: F32 = self.fTempPerm121;
		let mut fTemp158: F32 = self.fTempPerm122;
		let mut fTemp159: F32 = self.fTempPerm123;
		let mut fTemp160: F32 = self.fTempPerm124;
		let mut fTemp161: F32 = self.fTempPerm125;
		let mut fTemp162: F32 = self.fTempPerm126;
		let mut fTemp163: F32 = self.fTempPerm127;
		let mut fTemp164: F32 = self.fTempPerm128;
		let mut fTemp165: F32 = self.fTempPerm129;
		let mut fTemp166: F32 = self.fTempPerm130;
		let mut fTemp167: F32 = self.fTempPerm131;
		let mut fTemp168: F32 = self.fTempPerm132;
		let mut fTemp169: F32 = self.fTempPerm133;
		let mut fTemp170: F32 = self.fTempPerm134;
		let mut fTemp171: F32 = self.fTempPerm135;
		let mut fTemp172: F32 = self.fTempPerm136;
		let mut fTemp173: F32 = self.fTempPerm137;
		let mut fTemp174: F32 = self.fTempPerm138;
		let mut fSlow71: F32 = 2.0 * fSlow48;
		let mut fTemp175: F32 = self.fTempPerm139;
		let mut fSlow72: F32 = ((iSlow47 != 0) as i32) as u32 as F32;
		let mut fTemp176: F32 = self.fTempPerm140;
		let mut fTemp177: F32 = self.fTempPerm141;
		let mut fTemp178: F32 = self.fTempPerm142;
		let mut fTemp179: F32 = self.fTempPerm143;
		let mut fTemp180: F32 = self.fTempPerm144;
		let mut fTemp181: F32 = self.fTempPerm145;
		let mut fTemp182: F32 = self.fTempPerm146;
		let mut fTemp183: F32 = self.fTempPerm147;
		let mut fTemp184: F32 = self.fTempPerm148;
		let mut fTemp185: F32 = self.fTempPerm149;
		let mut fTemp186: F32 = self.fTempPerm150;
		let mut fTemp187: F32 = self.fTempPerm151;
		let mut fTemp188: F32 = self.fTempPerm152;
		let mut fTemp189: F32 = self.fTempPerm153;
		let mut fTemp190: F32 = self.fTempPerm154;
		let mut fTemp191: F32 = self.fTempPerm155;
		let mut fTemp192: F32 = self.fTempPerm156;
		let mut fTemp193: F32 = self.fTempPerm157;
		let mut fTemp194: F32 = self.fTempPerm158;
		let mut fTemp195: F32 = self.fTempPerm159;
		let mut fSlow73: F32 = ((iSlow41 != 0) as i32) as u32 as F32;
		let mut fTemp198: F32 = self.fTempPerm160;
		let mut fTemp199: F32 = self.fTempPerm161;
		let mut fSlow74: F32 = 0.9 * self.fHslider14;
		let zipped_iterators = inputs0.zip(inputs1).zip(inputs2).zip(inputs3).zip(outputs0).zip(outputs1).zip(outputs2).zip(outputs3).zip(outputs4).zip(outputs5).zip(outputs6);
		for ((((((((((input0, input1), input2), input3), output0), output1), output2), output3), output4), output5), output6) in zipped_iterators {
			let mut fRec25: F32 = 0.0;
			let mut fRec26: F32 = 0.0;
			let mut fRec27: F32 = 0.0;
			let mut fRec40: F32 = 0.0;
			let mut fRec41: F32 = 0.0;
			let mut fRec42: F32 = 0.0;
			let mut fRec56: F32 = 0.0;
			let mut fRec70: F32 = 0.0;
			let mut fRec73: F32 = 0.0;
			let mut fRec74: F32 = 0.0;
			let mut fRec75: F32 = 0.0;
			let mut fRec78: F32 = 0.0;
			let mut fRec79: F32 = 0.0;
			let mut fRec80: F32 = 0.0;
			self.fVec0[0] = fSlow0;
			self.iVec1[0] = 1;
			let mut iTemp0: i32 = (fSlow0 > self.fVec0[1]) as i32;
			self.fVec2[0] = fSlow1;
			let mut fTemp1: F32 = if ((fSlow1 != self.fVec2[1]) as i32) | iTemp0 != 0 {fSlow2} else {self.fRec0[1] + -1.0};
			self.fRec0[0] = fTemp1;
			self.fRec1[0] = if iTemp0 != 0 {fSlow1} else {if (fTemp1 > 0.0) as i32 != 0 {self.fRec1[1] + (fSlow1 - self.fRec1[1]) / F32::max(1.0, fTemp1)} else {fSlow1}};
			let mut iTemp2: i32 = (F32::abs(self.fRec1[0]) > 0.0001) as i32;
			let mut fTemp3: F32 = (iTemp2) as F32;
			let mut iTemp4: i32 = (fTemp3 != 0.0) as i32;
			if iTemp4 != 0 {
				iTemp5 = i32::wrapping_sub(1, self.iVec1[1]);
				self.iRec3[0] = i32::wrapping_add(i32::wrapping_mul(1103515245, i32::wrapping_add(self.iRec3[1], i32::wrapping_mul(iSlow4, iTemp5))), 12345);
				iTemp6 = i32::wrapping_mul(1664525, self.iRec3[0] ^ (self.iRec3[0] >> 15));
				self.fRec2[0] = self.fConst1 * self.fRec2[1] + self.fConst3 * (i32::wrapping_mul(1013904223, iTemp6 ^ (iTemp6 >> 13))) as F32;
			}
				let mut fTemp7: F32 = (i32::wrapping_sub(1, iTemp0)) as F32;
				let mut fTemp8: F32 = 1.0 - self.fConst4 * fTemp7;
				if iTemp4 != 0 {
					self.fRec4[0] = fSlow5 * fTemp8 + self.fConst4 * fTemp7 * self.fRec4[1];
					fTemp9 = self.fConst5 * self.fRec1[0] * self.fRec4[0] * self.fRec2[0] * fTemp3;
				}
					let mut fTemp10: F32 = ((iTemp2 != 0) as i32) as u32 as F32;
					let mut fTemp11: F32 = fTemp10 * fTemp9;
					let mut fTemp12: F32 = F32::floor(fTemp11);
					let mut iTemp13: i32 = (fTemp12) as i32;
					let mut fTemp14: F32 = fTemp11 - fTemp12;
					self.fRec6[0] = if (fSlow0 < self.fVec0[1]) as i32 != 0 {self.fRec5[1]} else {self.fRec6[1]};
					let mut fTemp15: F32 = if (0.0 >= self.fRec6[0]) as i32 != 0 {fSlow7} else {-fSlow7};
					let mut fTemp16: F32 = 5.0 * fTemp15;
					self.fRec7[0] = fSlow17 * (self.fRec7[1] + 1.0);
					let mut fTemp17: F32 = F32::max(0.0, F32::min(1.0, self.fConst6 * (self.fRec7[0] / F32::max(fSlow16 * (fSlow15 * self.fRec1[0] + 1.0), 0.0001))));
					let mut fTemp18: F32 = F32::max(F32::max(0.001, fSlow20 * (fSlow19 * self.fRec1[0] + 1.0)), 0.0001);
					self.fRec8[0] = fSlow0 * (self.fRec8[1] + 1.0);
					let mut fTemp19: F32 = self.fConst6 * self.fRec8[0];
					let mut fTemp20: F32 = F32::max(0.0, F32::min(1.0, (fTemp19 - fTemp18) / F32::max(fSlow28 * (fSlow27 * self.fRec1[0] + 1.0), 0.0001)));
					self.fRec9[0] = if iTemp0 != 0 {self.fRec5[1]} else {self.fRec9[1]};
					let mut fTemp21: F32 = if (1.0 >= self.fRec9[0]) as i32 != 0 {fSlow30} else {-fSlow30};
					let mut fTemp22: F32 = 5.0 * fTemp21;
					let mut fTemp23: F32 = F32::max(0.0, F32::min(1.0, self.fConst6 * (self.fRec8[0] / fTemp18)));
					self.fRec5[0] = if iSlow6 != 0 {if (fTemp19 < fTemp18) as i32 != 0 {self.fRec9[0] + (1.0 - self.fRec9[0]) * if (F32::abs(fTemp22) < 0.001) as i32 != 0 {fTemp23} else {(1.0 - F32::exp(-(5.0 * fTemp21 * fTemp23))) / (1.0 - F32::exp(-fTemp22))}} else {fSlow29 * if iSlow24 != 0 {fTemp20} else {(1.0 - F32::exp(-(5.0 * fSlow22 * fTemp20))) / fSlow25} + 1.0}} else {self.fRec6[0] * (1.0 - if (F32::abs(fTemp16) < 0.001) as i32 != 0 {fTemp17} else {(1.0 - F32::exp(-(5.0 * fTemp15 * fTemp17))) / (1.0 - F32::exp(-fTemp16))})};
					self.fVec3[0] = fSlow31;
					let mut fTemp24: F32 = if ((fSlow31 != self.fVec3[1]) as i32) | iTemp0 != 0 {fSlow2} else {self.fRec15[1] + -1.0};
					self.fRec15[0] = fTemp24;
					self.fRec16[0] = if iTemp0 != 0 {fSlow31} else {if (fTemp24 > 0.0) as i32 != 0 {self.fRec16[1] + (fSlow31 - self.fRec16[1]) / F32::max(1.0, fTemp24)} else {fSlow31}};
					let mut fTemp25: F32 = F32::tan(self.fConst7 * F32::max(1e+01, F32::min(8e+03, self.fRec16[0])));
					let mut fTemp26: F32 = fTemp25 + 1.0;
					self.fVec4[0] = fSlow32;
					let mut fTemp27: F32 = if ((fSlow32 != self.fVec4[1]) as i32) | iTemp0 != 0 {fSlow2} else {self.fRec17[1] + -1.0};
					self.fRec17[0] = fTemp27;
					self.fRec18[0] = if iTemp0 != 0 {fSlow32} else {if (fTemp27 > 0.0) as i32 != 0 {self.fRec18[1] + (fSlow32 - self.fRec18[1]) / F32::max(1.0, fTemp27)} else {fSlow32}};
					let mut fTemp28: F32 = F32::max(0.0, F32::min(1.0, self.fRec18[0]));
					let mut fTemp29: F32 = if (fTemp28 > 0.85) as i32 != 0 {6.8 * (fTemp28 + -0.85) + 1.98} else {2.0 * (1.0 - F32::powf(0.01, F32::powf(1.1764706 * fTemp28, 1.5)))};
					self.iRec19[0] = i32::wrapping_add(i32::wrapping_mul(1103515245, self.iRec19[1]), 12345);
					let mut fTemp30: F32 = (self.iRec19[0]) as F32;
					self.fRec20[0] = fSlow33 * fTemp8 + self.fConst4 * fTemp7 * self.fRec20[1];
					let mut iTemp31: i32 = (self.fRec20[0] > 0.0) as i32;
					self.fVec5[0] = fSlow40;
					let mut fTemp32: F32 = if ((fSlow40 != self.fVec5[1]) as i32) | iTemp0 != 0 {fSlow2} else {self.fRec21[1] + -1.0};
					self.fRec21[0] = fTemp32;
					self.fRec22[0] = if iTemp0 != 0 {fSlow40} else {if (fTemp32 > 0.0) as i32 != 0 {self.fRec22[1] + (fSlow40 - self.fRec22[1]) / F32::max(1.0, fTemp32)} else {fSlow40}};
					if iSlow49 | (iSlow46 | (iSlow37 | iSlow43)) != 0 {
						fTemp33 = F32::max(0.0, F32::min(1.0, self.fRec22[0]));
					}
						if iSlow37 | iSlow43 != 0 {
							iTemp34 = (fTemp33 > 0.5) as i32;
						}
							self.fRec28[0] = fSlow50 * fTemp8 + self.fConst4 * fTemp7 * self.fRec28[1];
							self.fVec6[0] = fSlow53;
							let mut fTemp35: F32 = if ((fSlow53 != self.fVec6[1]) as i32) | iTemp0 != 0 {fSlow2} else {self.fRec29[1] + -1.0};
							self.fRec29[0] = fTemp35;
							self.fRec30[0] = if iTemp0 != 0 {fSlow53} else {if (fTemp35 > 0.0) as i32 != 0 {self.fRec30[1] + (fSlow53 - self.fRec30[1]) / F32::max(1.0, fTemp35)} else {fSlow53}};
							let mut fTemp36: F32 = F32::max(0.5, F32::min(8.0, self.fRec30[0] * (fSlow52 * self.fRec28[0] + 1.0)));
							if iSlow49 | (iSlow46 | iSlow37) != 0 {
								fTemp37 = fTemp36 + -0.5;
							}
								if iSlow37 != 0 {
									fTemp38 = 1.72 * (1.0 - 0.008695652 * F32::max(0.0, F32::min(1.4e+02, 23.09091 * fTemp37)));
								}
									if iTemp4 != 0 {
										fTemp39 = if iTemp5 != 0 {0.0} else {fSlow59 + self.fRec33[1]};
										self.fRec33[0] = fTemp39 - F32::floor(fTemp39);
										self.fRec32[0] = if (self.fRec33[0] < self.fRec33[1]) as i32 != 0 {4.656613e-10 * fTemp30} else {self.fRec32[1]};
										fTemp40 = F32::floor(32768.0 * self.fRec32[0] + 0.5);
										self.fVec7[0] = fTemp40;
										self.fRec31[0] = fSlow60 * (3.0517578e-05 * (fTemp40 + self.fVec7[1]) - fSlow58 * self.fRec31[1]);
										fTemp41 = self.fRec1[0] * fTemp3 * (fSlow62 + 0.1 * self.fRec31[0]);
									}
										self.fVec8[0] = fSlow63;
										let mut fTemp42: F32 = if ((fSlow63 != self.fVec8[1]) as i32) | iTemp0 != 0 {fSlow2} else {self.fRec34[1] + -1.0};
										self.fRec34[0] = fTemp42;
										self.fRec35[0] = if iTemp0 != 0 {fSlow63} else {if (fTemp42 > 0.0) as i32 != 0 {self.fRec35[1] + (fSlow63 - self.fRec35[1]) / F32::max(1.0, fTemp42)} else {fSlow63}};
										let mut fTemp43: F32 = F32::max(2e+01, F32::min(1.8e+04, self.fRec35[0] * F32::exp(0.6931472 * fTemp10 * fTemp41) * (fSlow54 * self.fRec28[0] + 1.0)));
										if iSlow37 | iSlow43 != 0 {
											fTemp44 = F32::max(2e+01, F32::min(self.fConst8, fTemp43));
											fTemp45 = F32::tan(self.fConst7 * fTemp44);
										}
											if iSlow37 != 0 {
												fTemp46 = fTemp45 + fTemp38;
												fTemp47 = fTemp45 * fTemp46 + 1.0;
												fTemp48 = 0.2 * self.fRec23[1] + 0.02;
												fTemp49 = fTemp48 * F32::powf(VoiceDsp_faustpower3_f(F32::abs(fTemp48)) + 1.0, -0.33333334) + -0.019999947;
											}
												self.fVec9[0] = fSlow65;
												let mut fTemp50: F32 = if ((fSlow65 != self.fVec9[1]) as i32) | iTemp0 != 0 {fSlow2} else {self.fRec36[1] + -1.0};
												self.fRec36[0] = fTemp50;
												self.fRec37[0] = if iTemp0 != 0 {fSlow65} else {if (fTemp50 > 0.0) as i32 != 0 {self.fRec37[1] + (fSlow65 - self.fRec37[1]) / F32::max(1.0, fTemp50)} else {fSlow65}};
												let mut fTemp51: F32 = F32::max(0.0, F32::min(1.0, self.fRec37[0] + fSlow64 * self.fRec28[0]));
												if iSlow49 | (iSlow46 | (iSlow37 | iSlow43)) != 0 {
													fTemp52 = *input0;
												}
													if iSlow37 != 0 {
														fTemp53 = fTemp52 * F32::powf(1e+01, 0.52 * F32::powf(F32::max(0.0, F32::min(1.0, fTemp51)), 1.5));
														fTemp54 = fTemp53 * F32::powf(VoiceDsp_faustpower4_f(F32::abs(0.5 * fTemp53)) + 1.0, -0.25) + 4.656613e-16 * fTemp30 * ((fTemp38 < 0.0) as i32) as u32 as F32 - (5.0 * fTemp46 * fTemp49 + self.fRec24[1]);
														fTemp55 = fTemp45 * fTemp54 / fTemp47;
														fTemp56 = 5.0 * fTemp49;
														self.fRec23[0] = fTemp56 + 2.0 * fTemp55;
														fTemp57 = fTemp56 + fTemp55;
														fTemp58 = fTemp45 * fTemp57;
														self.fRec24[0] = self.fRec24[1] + 2.0 * fTemp58;
														fRec25 = self.fRec24[1] + fTemp58;
														fRec26 = fTemp57;
														fRec27 = fTemp54 / fTemp47;
													}
														if iSlow37 | iSlow43 != 0 {
															fTemp59 = 2.0 * fTemp33;
															fTemp60 = 1.0 - fTemp59;
															fTemp61 = fTemp59 + -1.0;
															fTemp62 = 1.0 - fTemp33;
														}
															if iSlow37 != 0 {
																fTemp63 = if iTemp34 != 0 {2.0 * fRec26 * fTemp62 + fRec27 * fTemp61} else {fRec25 * fTemp60 + 2.0 * fRec26 * fTemp33};
															}
																if iSlow66 & iSlow37 != 0 {
																	fTemp64 = 0.2 * self.fRec38[1] + 0.02;
																	fTemp65 = fTemp64 * F32::powf(VoiceDsp_faustpower3_f(F32::abs(fTemp64)) + 1.0, -0.33333334) + -0.019999947;
																	fTemp66 = fTemp63 - (5.0 * fTemp46 * fTemp65 + self.fRec39[1]);
																	fTemp67 = fTemp45 * fTemp66 / fTemp47;
																	fTemp68 = 5.0 * fTemp65;
																	self.fRec38[0] = fTemp68 + 2.0 * fTemp67;
																	fTemp69 = fTemp68 + fTemp67;
																	fTemp70 = fTemp45 * fTemp69;
																	self.fRec39[0] = self.fRec39[1] + 2.0 * fTemp70;
																	fRec40 = self.fRec39[1] + fTemp70;
																	fRec41 = fTemp69;
																	fRec42 = fTemp66 / fTemp47;
																	fTemp71 = fSlow38 * if iTemp34 != 0 {2.0 * fRec41 * fTemp62 + fRec42 * fTemp61} else {fRec40 * fTemp60 + 2.0 * fRec41 * fTemp33};
																}
																	if iSlow37 != 0 {
																		fTemp72 = fSlow36 * if iSlow39 != 0 {fSlow67 * fTemp71} else {fTemp63};
																	}
																		if iSlow46 != 0 {
																			fTemp73 = 1.0 - self.fRec51[1];
																		}
																			if iSlow49 | iSlow46 != 0 {
																				fTemp74 = 0.3465736 * fTemp33;
																				fTemp75 = fTemp43 * F32::exp(1.3862944 * *input3 * fTemp51);
																				fTemp76 = F32::tan(self.fConst7 * F32::max(1e+01, F32::min(self.fConst8, fTemp75 * F32::exp(-fTemp74))));
																			}
																				if iSlow46 != 0 {
																					fTemp77 = fTemp76 * fTemp73 + 1.0;
																					fTemp78 = 1.0 - self.fRec54[1];
																				}
																					if iSlow49 | iSlow46 != 0 {
																						fTemp79 = F32::tan(self.fConst7 * F32::max(1e+01, F32::min(self.fConst8, fTemp75 * F32::exp(fTemp74))));
																					}
																						if iSlow46 != 0 {
																							fTemp80 = fTemp79 * fTemp78 + 1.0;
																							fTemp81 = 1.0 - self.fRec53[1];
																						}
																							if iSlow49 | iSlow46 != 0 {
																								fTemp82 = F32::tan(self.fConst7 * F32::max(1e+01, F32::min(self.fConst8, fTemp75 * F32::exp(0.11552453 * fTemp33))));
																							}
																								if iSlow46 != 0 {
																									fTemp83 = fTemp82 * fTemp81 + 1.0;
																									fTemp84 = 1.0 - self.fRec52[1];
																								}
																									if iSlow49 | iSlow46 != 0 {
																										fTemp85 = F32::tan(self.fConst7 * F32::max(1e+01, F32::min(self.fConst8, fTemp75 * F32::exp(-(0.11552453 * fTemp33)))));
																									}
																										if iSlow46 != 0 {
																											fTemp86 = fTemp85 * fTemp84 + 1.0;
																											fTemp87 = fTemp77 * fTemp86 * fTemp83;
																											fTemp88 = 1.0 - self.fRec50[1];
																											fTemp89 = 1.0 - self.fRec49[1];
																											fTemp90 = 1.0 - self.fRec48[1];
																											fTemp91 = 1.0 - self.fRec55[1];
																											fTemp92 = 1.0 - self.fRec47[1];
																										}
																											if iSlow49 | iSlow46 != 0 {
																												fTemp93 = F32::max(0.0, F32::min(1.0, 0.18181819 * fTemp37));
																												fTemp94 = fTemp76 * fTemp85 * fTemp82 * fTemp79;
																											}
																												if iSlow46 != 0 {
																													fTemp95 = 4.4 * (fTemp94 * fTemp93 * fTemp92 * fTemp91 * fTemp90 * fTemp89 * fTemp88 / (fTemp87 * fTemp80)) + 1.0;
																													fTemp96 = fTemp80 * fTemp95;
																												}
																													if iSlow49 | iSlow46 != 0 {
																														fTemp97 = fTemp52 * fTemp76 * fTemp85 * fTemp82 * fTemp79;
																													}
																														if iSlow46 != 0 {
																															fTemp98 = fTemp85 * fTemp90;
																															fTemp99 = fTemp82 * fTemp89;
																															fTemp100 = fTemp79 * fTemp88;
																															fTemp101 = self.fRec46[1] + fTemp100 * (self.fRec45[1] + fTemp99 * (self.fRec44[1] + fTemp98 * self.fRec43[1] / fTemp77) / fTemp86) / fTemp83 + 0.5 * (fTemp97 * fTemp92 * fTemp90 * fTemp89 * fTemp88 / fTemp87);
																															fTemp102 = fTemp93 * fTemp91;
																															fTemp103 = 4.4 * (fTemp102 * fTemp101 / fTemp96);
																															fTemp104 = 0.5 * fTemp52;
																															fTemp105 = fTemp104 - fTemp103;
																															fTemp106 = self.fRec43[1] + fTemp76 * fTemp92 * fTemp105;
																															fTemp107 = fTemp106 / fTemp77;
																															self.fRec43[0] = fTemp107 + fTemp76 * (fTemp92 * fTemp105 - fTemp73 * fTemp106 / fTemp77);
																															fTemp108 = self.fRec44[1] + fTemp98 * fTemp106 / fTemp77;
																															fTemp109 = fTemp108 / fTemp86;
																															self.fRec44[0] = fTemp109 + fTemp85 * (fTemp90 * fTemp106 / fTemp77 - fTemp84 * fTemp108 / fTemp86);
																															fTemp110 = self.fRec45[1] + fTemp99 * fTemp108 / fTemp86;
																															fTemp111 = fTemp110 / fTemp83;
																															self.fRec45[0] = fTemp111 + fTemp82 * (fTemp89 * fTemp108 / fTemp86 - fTemp81 * fTemp110 / fTemp83);
																															fTemp112 = self.fRec46[1] + fTemp100 * fTemp110 / fTemp83;
																															fTemp113 = fTemp112 / fTemp80;
																															self.fRec46[0] = fTemp113 + fTemp79 * (fTemp88 * fTemp110 / fTemp83 - fTemp78 * fTemp112 / fTemp80);
																															fTemp114 = fTemp104 - (fTemp103 + fTemp107);
																															fTemp115 = VoiceDsp_faustpower2_f(fTemp114);
																															fTemp116 = 0.25 * fTemp115;
																															fTemp117 = 1.0 - if (fTemp116 < 9.0) as i32 != 0 {(fTemp116 + 27.0) / (2.25 * fTemp115 + 27.0)} else {1.0 / F32::max(F32::abs(0.5 * fTemp114), 1e-09)};
																															self.fRec47[0] = fTemp117;
																															fTemp118 = fTemp107 - fTemp109;
																															fTemp119 = VoiceDsp_faustpower2_f(fTemp118);
																															fTemp120 = 0.25 * fTemp119;
																															fTemp121 = 1.0 - if (fTemp120 < 9.0) as i32 != 0 {(fTemp120 + 27.0) / (2.25 * fTemp119 + 27.0)} else {1.0 / F32::max(F32::abs(0.5 * fTemp118), 1e-09)};
																															self.fRec48[0] = fTemp121;
																															fTemp122 = fTemp109 - fTemp111;
																															fTemp123 = VoiceDsp_faustpower2_f(fTemp122);
																															fTemp124 = 0.25 * fTemp123;
																															fTemp125 = 1.0 - if (fTemp124 < 9.0) as i32 != 0 {(fTemp124 + 27.0) / (2.25 * fTemp123 + 27.0)} else {1.0 / F32::max(F32::abs(0.5 * fTemp122), 1e-09)};
																															self.fRec49[0] = fTemp125;
																															fTemp126 = fTemp111 - fTemp113;
																															fTemp127 = VoiceDsp_faustpower2_f(fTemp126);
																															fTemp128 = 0.25 * fTemp127;
																															fTemp129 = 1.0 - if (fTemp128 < 9.0) as i32 != 0 {(fTemp128 + 27.0) / (2.25 * fTemp127 + 27.0)} else {1.0 / F32::max(F32::abs(0.5 * fTemp126), 1e-09)};
																															self.fRec50[0] = fTemp129;
																															self.fRec51[0] = fTemp117;
																															self.fRec52[0] = fTemp121;
																															self.fRec53[0] = fTemp125;
																															self.fRec54[0] = fTemp129;
																															fTemp130 = VoiceDsp_faustpower2_f(fTemp101) / (VoiceDsp_faustpower2_f(fTemp80) * VoiceDsp_faustpower2_f(fTemp95));
																															fTemp131 = 25.0 * fTemp130;
																															self.fRec55[0] = 1.0 - if (fTemp131 < 9.0) as i32 != 0 {(fTemp131 + 27.0) / (225.0 * fTemp130 + 27.0)} else {1.0 / F32::max(F32::abs(5.0 * (fTemp101 / fTemp96)), 1e-09)};
																															fRec56 = fTemp101 * (2.2 * fTemp102 + 1.0) / fTemp96;
																															fTemp132 = fSlow69 * fRec56;
																														}
																															if iSlow49 != 0 {
																																fTemp133 = 1.0 - self.fRec65[1];
																																fTemp134 = fTemp76 * fTemp133 + 1.0;
																																fTemp135 = 1.0 - self.fRec68[1];
																																fTemp136 = fTemp79 * fTemp135 + 1.0;
																																fTemp137 = 1.0 - self.fRec67[1];
																																fTemp138 = fTemp82 * fTemp137 + 1.0;
																																fTemp139 = 1.0 - self.fRec66[1];
																																fTemp140 = fTemp85 * fTemp139 + 1.0;
																																fTemp141 = fTemp134 * fTemp140 * fTemp138;
																																fTemp142 = 1.0 - self.fRec64[1];
																																fTemp143 = 1.0 - self.fRec63[1];
																																fTemp144 = 1.0 - self.fRec62[1];
																																fTemp145 = 1.0 - self.fRec69[1];
																																fTemp146 = 1.0 - self.fRec61[1];
																																fTemp147 = fTemp136 * (4.2 * (fTemp94 * fTemp146 * fTemp93 * fTemp145 * fTemp144 * fTemp143 * fTemp142 / (fTemp141 * fTemp136)) + 1.0);
																																fTemp148 = 1.47 * fTemp93 + 1.0;
																																fTemp149 = fTemp85 * fTemp144;
																																fTemp150 = fTemp82 * fTemp143;
																																fTemp151 = fTemp79 * fTemp142;
																																fTemp152 = self.fRec60[1] + fTemp151 * (self.fRec59[1] + fTemp150 * (self.fRec58[1] + fTemp149 * self.fRec57[1] / fTemp134) / fTemp140) / fTemp138 + 0.5 * (fTemp97 * fTemp146 * fTemp148 * fTemp144 * fTemp143 * fTemp142 / fTemp141);
																																fTemp153 = 0.5 * fTemp52 * fTemp148 - 4.2 * (fTemp93 * fTemp145 * fTemp152 / fTemp147);
																																fTemp154 = self.fRec57[1] + fTemp76 * fTemp146 * fTemp153;
																																fTemp155 = fTemp154 / fTemp134;
																																self.fRec57[0] = fTemp155 + fTemp76 * (fTemp146 * fTemp153 - fTemp133 * fTemp154 / fTemp134);
																																fTemp156 = self.fRec58[1] + fTemp149 * fTemp154 / fTemp134;
																																fTemp157 = fTemp156 / fTemp140;
																																self.fRec58[0] = fTemp157 + fTemp85 * (fTemp144 * fTemp154 / fTemp134 - fTemp139 * fTemp156 / fTemp140);
																																fTemp158 = self.fRec59[1] + fTemp150 * fTemp156 / fTemp140;
																																fTemp159 = fTemp158 / fTemp138;
																																self.fRec59[0] = fTemp159 + fTemp82 * (fTemp143 * fTemp156 / fTemp140 - fTemp137 * fTemp158 / fTemp138);
																																fTemp160 = self.fRec60[1] + fTemp151 * fTemp158 / fTemp138;
																																fTemp161 = fTemp160 / fTemp136;
																																self.fRec60[0] = fTemp161 + fTemp79 * (fTemp142 * fTemp158 / fTemp138 - fTemp135 * fTemp160 / fTemp136);
																																fTemp162 = VoiceDsp_faustpower2_f(fTemp153);
																																fTemp163 = 2.56 * fTemp162;
																																self.fRec61[0] = 1.0 - if (fTemp163 < 9.0) as i32 != 0 {(fTemp163 + 27.0) / (23.04 * fTemp162 + 27.0)} else {1.0 / F32::max(F32::abs(1.6 * fTemp153), 1e-09)};
																																fTemp164 = VoiceDsp_faustpower2_f(fTemp154) / VoiceDsp_faustpower2_f(fTemp134);
																																fTemp165 = 2.56 * fTemp164;
																																fTemp166 = 1.0 - if (fTemp165 < 9.0) as i32 != 0 {(fTemp165 + 27.0) / (23.04 * fTemp164 + 27.0)} else {1.0 / F32::max(F32::abs(1.6 * fTemp155), 1e-09)};
																																self.fRec62[0] = fTemp166;
																																fTemp167 = VoiceDsp_faustpower2_f(fTemp156) / VoiceDsp_faustpower2_f(fTemp140);
																																fTemp168 = 2.56 * fTemp167;
																																fTemp169 = 1.0 - if (fTemp168 < 9.0) as i32 != 0 {(fTemp168 + 27.0) / (23.04 * fTemp167 + 27.0)} else {1.0 / F32::max(F32::abs(1.6 * fTemp157), 1e-09)};
																																self.fRec63[0] = fTemp169;
																																fTemp170 = VoiceDsp_faustpower2_f(fTemp158) / VoiceDsp_faustpower2_f(fTemp138);
																																fTemp171 = 2.56 * fTemp170;
																																fTemp172 = 1.0 - if (fTemp171 < 9.0) as i32 != 0 {(fTemp171 + 27.0) / (23.04 * fTemp170 + 27.0)} else {1.0 / F32::max(F32::abs(1.6 * fTemp159), 1e-09)};
																																self.fRec64[0] = fTemp172;
																																self.fRec65[0] = fTemp166;
																																self.fRec66[0] = fTemp169;
																																self.fRec67[0] = fTemp172;
																																fTemp173 = VoiceDsp_faustpower2_f(fTemp160) / VoiceDsp_faustpower2_f(fTemp136);
																																fTemp174 = 2.56 * fTemp173;
																																self.fRec68[0] = 1.0 - if (fTemp174 < 9.0) as i32 != 0 {(fTemp174 + 27.0) / (23.04 * fTemp173 + 27.0)} else {1.0 / F32::max(F32::abs(1.6 * fTemp161), 1e-09)};
																															}
																																self.fRec69[0] = 0.0;
																																if iSlow49 != 0 {
																																	fRec70 = fTemp152 / fTemp147;
																																	fTemp175 = fSlow71 * fRec70;
																																}
																																	if iSlow43 != 0 {
																																		fTemp176 = fTemp45 + 1.0 / F32::max(0.5, fTemp36 / (1.2 * VoiceDsp_faustpower2_f(F32::max(0.0, 1.0 - 0.0013333333 * fTemp44)) + 1.0));
																																		fTemp177 = fTemp45 * fTemp176 + 1.0;
																																		fTemp178 = F32::tanh(1.7 * self.fRec71[1] + 0.15) - self.fConst9;
																																		fTemp179 = fTemp52 - (self.fConst10 * fTemp176 * fTemp178 + self.fRec72[1]);
																																		fTemp180 = fTemp45 * fTemp179 / fTemp177;
																																		fTemp181 = self.fConst10 * fTemp178;
																																		self.fRec71[0] = fTemp181 + 2.0 * fTemp180;
																																		fTemp182 = fTemp181 + fTemp180;
																																		fTemp183 = fTemp45 * fTemp182;
																																		self.fRec72[0] = self.fRec72[1] + 2.0 * fTemp183;
																																		fRec73 = self.fRec72[1] + fTemp183;
																																		fRec74 = fTemp182;
																																		fRec75 = fTemp179 / fTemp177;
																																		fTemp184 = fRec73 + fRec75;
																																		fTemp185 = 1.0 - fTemp51;
																																		fTemp186 = fTemp185 * if iTemp34 != 0 {2.0 * fTemp184 * fTemp62 + fRec75 * fTemp61} else {fRec73 * fTemp60 + 2.0 * fTemp184 * fTemp33} + fRec74 * fTemp51;
																																	}
																																		if iSlow66 & iSlow43 != 0 {
																																			fTemp187 = F32::tanh(1.7 * self.fRec76[1] + 0.15) - self.fConst9;
																																			fTemp188 = fTemp186 - (self.fConst10 * fTemp176 * fTemp187 + self.fRec77[1]);
																																			fTemp189 = fTemp45 * fTemp188 / fTemp177;
																																			fTemp190 = self.fConst10 * fTemp187;
																																			self.fRec76[0] = fTemp190 + 2.0 * fTemp189;
																																			fTemp191 = fTemp190 + fTemp189;
																																			fTemp192 = fTemp45 * fTemp191;
																																			self.fRec77[0] = self.fRec77[1] + 2.0 * fTemp192;
																																			fRec78 = self.fRec77[1] + fTemp192;
																																			fRec79 = fTemp191;
																																			fRec80 = fTemp188 / fTemp177;
																																			fTemp193 = fRec78 + fRec80;
																																			fTemp194 = fSlow38 * (fTemp185 * if iTemp34 != 0 {2.0 * fTemp193 * fTemp62 + fRec80 * fTemp61} else {fRec78 * fTemp60 + 2.0 * fTemp193 * fTemp33} + fRec79 * fTemp51);
																																		}
																																			if iSlow43 != 0 {
																																				fTemp195 = fSlow42 * if iSlow39 != 0 {fSlow67 * fTemp194} else {fTemp186};
																																			}
																																				let mut fTemp196: F32 = fSlow73 * fTemp195 + fSlow72 * fTemp175 + fSlow70 * fTemp132 + fSlow68 * fTemp72;
																																				let mut fTemp197: F32 = (iTemp31) as F32;
																																				if (fTemp197 != 0.0) as i32 != 0 {
																																					fTemp198 = F32::max(self.fRec20[0], 0.001);
																																					fTemp199 = 0.8 * (fTemp197 * F32::tanh(1.25 * fTemp198 * fTemp196) * F32::powf(1e+01, 0.1 * self.fRec20[0]) / fTemp198);
																																				}
																																					let mut fTemp200: F32 = if iTemp31 != 0 {((iTemp31 != 0) as i32) as u32 as F32 * fTemp199} else {fTemp196} + 4.656613e-16 * fTemp30 * ((fTemp29 > 2.0) as i32) as u32 as F32;
																																					self.fRec10[0] = 2.0 * (self.fRec10[1] + fTemp25 * (fTemp200 - self.fRec10[1]) / fTemp26) - self.fRec10[1];
																																					let mut fTemp201: F32 = 1.0 - fTemp25 / fTemp26;
																																					let mut fTemp202: F32 = 1.0 - self.fRec13[1];
																																					let mut fTemp203: F32 = 1.0 - fTemp25 * fTemp29 * fTemp202 * fTemp201 / fTemp26;
																																					let mut fTemp204: F32 = fTemp200 + self.fRec12[1] - (self.fRec10[1] + fTemp25 * self.fRec11[1] / fTemp26);
																																					let mut fTemp205: F32 = fTemp29 * fTemp202 * fTemp201 * fTemp204 / fTemp203;
																																					let mut fTemp206: F32 = fTemp25 * (fTemp205 - self.fRec11[1]) / fTemp26;
																																					self.fRec11[0] = 2.0 * (self.fRec11[1] + fTemp206) - self.fRec11[1];
																																					self.fRec12[0] = 2.0 * (self.fRec12[1] + fTemp25 * (fTemp205 - (fTemp206 + self.fRec11[1] + self.fRec12[1])) / fTemp26) - self.fRec12[1];
																																					let mut fTemp207: F32 = fTemp29 * fTemp201 * fTemp204;
																																					let mut fTemp208: F32 = if ((fTemp207 / fTemp203) < 0.0) as i32 != 0 {0.85} else {1.0};
																																					let mut fTemp209: F32 = VoiceDsp_faustpower2_f(fTemp29) * VoiceDsp_faustpower2_f(fTemp201) * VoiceDsp_faustpower2_f(fTemp204) / (VoiceDsp_faustpower2_f(fTemp203) * VoiceDsp_faustpower2_f(fTemp208));
																																					self.fRec13[0] = 1.0 - if (fTemp209 < 9.0) as i32 != 0 {(fTemp209 + 27.0) / (9.0 * fTemp209 + 27.0)} else {1.0 / F32::max(F32::abs(fTemp207 / (fTemp203 * fTemp208)), 1e-09)};
																																					let mut fRec14: F32 = fTemp201 * fTemp204 / fTemp203;
																																					*output0 = fSlow74 * ((*input1 + fRec14 * self.fRec5[0]) * (fTemp14 * (fTemp14 * (fTemp14 * (fTemp14 * (0.0013333 * fTemp14 + 0.0096181) + 0.0555041) + 0.240227) + 0.693147) + 1.0) * (1 << std::cmp::min(30, std::cmp::max(0, iTemp13))) as F32 / (1 << std::cmp::min(30, std::cmp::max(0, -iTemp13))) as F32);
																																					*output1 = fTemp43;
																																					*output2 = fTemp36;
																																					*output3 = self.fRec22[0];
																																					*output4 = fTemp51;
																																					*output5 = self.fRec16[0];
																																					*output6 = self.fRec18[0];
																																					self.fVec0[1] = self.fVec0[0];
																																					self.iVec1[1] = self.iVec1[0];
																																					self.fVec2[1] = self.fVec2[0];
																																					self.fRec0[1] = self.fRec0[0];
																																					self.fRec1[1] = self.fRec1[0];
																																					if iTemp4 != 0 {
																																						self.iRec3[1] = self.iRec3[0];
																																						self.fRec2[1] = self.fRec2[0];
																																						self.fRec4[1] = self.fRec4[0];
																																					}
																																						self.fRec6[1] = self.fRec6[0];
																																						self.fRec7[1] = self.fRec7[0];
																																						self.fRec8[1] = self.fRec8[0];
																																						self.fRec9[1] = self.fRec9[0];
																																						self.fRec5[1] = self.fRec5[0];
																																						self.fVec3[1] = self.fVec3[0];
																																						self.fRec15[1] = self.fRec15[0];
																																						self.fRec16[1] = self.fRec16[0];
																																						self.fVec4[1] = self.fVec4[0];
																																						self.fRec17[1] = self.fRec17[0];
																																						self.fRec18[1] = self.fRec18[0];
																																						self.iRec19[1] = self.iRec19[0];
																																						self.fRec20[1] = self.fRec20[0];
																																						self.fVec5[1] = self.fVec5[0];
																																						self.fRec21[1] = self.fRec21[0];
																																						self.fRec22[1] = self.fRec22[0];
																																						self.fRec28[1] = self.fRec28[0];
																																						self.fVec6[1] = self.fVec6[0];
																																						self.fRec29[1] = self.fRec29[0];
																																						self.fRec30[1] = self.fRec30[0];
																																						if iTemp4 != 0 {
																																							self.fRec33[1] = self.fRec33[0];
																																							self.fRec32[1] = self.fRec32[0];
																																							self.fVec7[1] = self.fVec7[0];
																																							self.fRec31[1] = self.fRec31[0];
																																						}
																																							self.fVec8[1] = self.fVec8[0];
																																							self.fRec34[1] = self.fRec34[0];
																																							self.fRec35[1] = self.fRec35[0];
																																							self.fVec9[1] = self.fVec9[0];
																																							self.fRec36[1] = self.fRec36[0];
																																							self.fRec37[1] = self.fRec37[0];
																																							if iSlow37 != 0 {
																																								self.fRec23[1] = self.fRec23[0];
																																								self.fRec24[1] = self.fRec24[0];
																																							}
																																								if iSlow66 & iSlow37 != 0 {
																																									self.fRec38[1] = self.fRec38[0];
																																									self.fRec39[1] = self.fRec39[0];
																																								}
																																									if iSlow46 != 0 {
																																										self.fRec43[1] = self.fRec43[0];
																																										self.fRec44[1] = self.fRec44[0];
																																										self.fRec45[1] = self.fRec45[0];
																																										self.fRec46[1] = self.fRec46[0];
																																										self.fRec47[1] = self.fRec47[0];
																																										self.fRec48[1] = self.fRec48[0];
																																										self.fRec49[1] = self.fRec49[0];
																																										self.fRec50[1] = self.fRec50[0];
																																										self.fRec51[1] = self.fRec51[0];
																																										self.fRec52[1] = self.fRec52[0];
																																										self.fRec53[1] = self.fRec53[0];
																																										self.fRec54[1] = self.fRec54[0];
																																										self.fRec55[1] = self.fRec55[0];
																																									}
																																										if iSlow49 != 0 {
																																											self.fRec57[1] = self.fRec57[0];
																																											self.fRec58[1] = self.fRec58[0];
																																											self.fRec59[1] = self.fRec59[0];
																																											self.fRec60[1] = self.fRec60[0];
																																											self.fRec61[1] = self.fRec61[0];
																																											self.fRec62[1] = self.fRec62[0];
																																											self.fRec63[1] = self.fRec63[0];
																																											self.fRec64[1] = self.fRec64[0];
																																											self.fRec65[1] = self.fRec65[0];
																																											self.fRec66[1] = self.fRec66[0];
																																											self.fRec67[1] = self.fRec67[0];
																																											self.fRec68[1] = self.fRec68[0];
																																										}
																																											self.fRec69[1] = self.fRec69[0];
																																											if iSlow43 != 0 {
																																												self.fRec71[1] = self.fRec71[0];
																																												self.fRec72[1] = self.fRec72[0];
																																											}
																																												if iSlow66 & iSlow43 != 0 {
																																													self.fRec76[1] = self.fRec76[0];
																																													self.fRec77[1] = self.fRec77[0];
																																												}
																																													self.fRec10[1] = self.fRec10[0];
																																													self.fRec11[1] = self.fRec11[0];
																																													self.fRec12[1] = self.fRec12[0];
																																													self.fRec13[1] = self.fRec13[0];
																																												}
																																												self.iTempPerm0 = iTemp5;
																																												self.iTempPerm1 = iTemp6;
																																												self.fTempPerm2 = fTemp9;
																																												self.fTempPerm3 = fTemp33;
																																												self.iTempPerm4 = iTemp34;
																																												self.fTempPerm5 = fTemp37;
																																												self.fTempPerm6 = fTemp38;
																																												self.fTempPerm7 = fTemp39;
																																												self.fTempPerm8 = fTemp40;
																																												self.fTempPerm9 = fTemp41;
																																												self.fTempPerm10 = fTemp44;
																																												self.fTempPerm11 = fTemp45;
																																												self.fTempPerm12 = fTemp46;
																																												self.fTempPerm13 = fTemp47;
																																												self.fTempPerm14 = fTemp48;
																																												self.fTempPerm15 = fTemp49;
																																												self.fTempPerm16 = fTemp52;
																																												self.fTempPerm17 = fTemp53;
																																												self.fTempPerm18 = fTemp54;
																																												self.fTempPerm19 = fTemp55;
																																												self.fTempPerm20 = fTemp56;
																																												self.fTempPerm21 = fTemp57;
																																												self.fTempPerm22 = fTemp58;
																																												self.fTempPerm23 = fTemp59;
																																												self.fTempPerm24 = fTemp60;
																																												self.fTempPerm25 = fTemp61;
																																												self.fTempPerm26 = fTemp62;
																																												self.fTempPerm27 = fTemp63;
																																												self.fTempPerm28 = fTemp64;
																																												self.fTempPerm29 = fTemp65;
																																												self.fTempPerm30 = fTemp66;
																																												self.fTempPerm31 = fTemp67;
																																												self.fTempPerm32 = fTemp68;
																																												self.fTempPerm33 = fTemp69;
																																												self.fTempPerm34 = fTemp70;
																																												self.fTempPerm35 = fTemp71;
																																												self.fTempPerm36 = fTemp72;
																																												self.fTempPerm37 = fTemp73;
																																												self.fTempPerm38 = fTemp74;
																																												self.fTempPerm39 = fTemp75;
																																												self.fTempPerm40 = fTemp76;
																																												self.fTempPerm41 = fTemp77;
																																												self.fTempPerm42 = fTemp78;
																																												self.fTempPerm43 = fTemp79;
																																												self.fTempPerm44 = fTemp80;
																																												self.fTempPerm45 = fTemp81;
																																												self.fTempPerm46 = fTemp82;
																																												self.fTempPerm47 = fTemp83;
																																												self.fTempPerm48 = fTemp84;
																																												self.fTempPerm49 = fTemp85;
																																												self.fTempPerm50 = fTemp86;
																																												self.fTempPerm51 = fTemp87;
																																												self.fTempPerm52 = fTemp88;
																																												self.fTempPerm53 = fTemp89;
																																												self.fTempPerm54 = fTemp90;
																																												self.fTempPerm55 = fTemp91;
																																												self.fTempPerm56 = fTemp92;
																																												self.fTempPerm57 = fTemp93;
																																												self.fTempPerm58 = fTemp94;
																																												self.fTempPerm59 = fTemp95;
																																												self.fTempPerm60 = fTemp96;
																																												self.fTempPerm61 = fTemp97;
																																												self.fTempPerm62 = fTemp98;
																																												self.fTempPerm63 = fTemp99;
																																												self.fTempPerm64 = fTemp100;
																																												self.fTempPerm65 = fTemp101;
																																												self.fTempPerm66 = fTemp102;
																																												self.fTempPerm67 = fTemp103;
																																												self.fTempPerm68 = fTemp104;
																																												self.fTempPerm69 = fTemp105;
																																												self.fTempPerm70 = fTemp106;
																																												self.fTempPerm71 = fTemp107;
																																												self.fTempPerm72 = fTemp108;
																																												self.fTempPerm73 = fTemp109;
																																												self.fTempPerm74 = fTemp110;
																																												self.fTempPerm75 = fTemp111;
																																												self.fTempPerm76 = fTemp112;
																																												self.fTempPerm77 = fTemp113;
																																												self.fTempPerm78 = fTemp114;
																																												self.fTempPerm79 = fTemp115;
																																												self.fTempPerm80 = fTemp116;
																																												self.fTempPerm81 = fTemp117;
																																												self.fTempPerm82 = fTemp118;
																																												self.fTempPerm83 = fTemp119;
																																												self.fTempPerm84 = fTemp120;
																																												self.fTempPerm85 = fTemp121;
																																												self.fTempPerm86 = fTemp122;
																																												self.fTempPerm87 = fTemp123;
																																												self.fTempPerm88 = fTemp124;
																																												self.fTempPerm89 = fTemp125;
																																												self.fTempPerm90 = fTemp126;
																																												self.fTempPerm91 = fTemp127;
																																												self.fTempPerm92 = fTemp128;
																																												self.fTempPerm93 = fTemp129;
																																												self.fTempPerm94 = fTemp130;
																																												self.fTempPerm95 = fTemp131;
																																												self.fTempPerm96 = fTemp132;
																																												self.fTempPerm97 = fTemp133;
																																												self.fTempPerm98 = fTemp134;
																																												self.fTempPerm99 = fTemp135;
																																												self.fTempPerm100 = fTemp136;
																																												self.fTempPerm101 = fTemp137;
																																												self.fTempPerm102 = fTemp138;
																																												self.fTempPerm103 = fTemp139;
																																												self.fTempPerm104 = fTemp140;
																																												self.fTempPerm105 = fTemp141;
																																												self.fTempPerm106 = fTemp142;
																																												self.fTempPerm107 = fTemp143;
																																												self.fTempPerm108 = fTemp144;
																																												self.fTempPerm109 = fTemp145;
																																												self.fTempPerm110 = fTemp146;
																																												self.fTempPerm111 = fTemp147;
																																												self.fTempPerm112 = fTemp148;
																																												self.fTempPerm113 = fTemp149;
																																												self.fTempPerm114 = fTemp150;
																																												self.fTempPerm115 = fTemp151;
																																												self.fTempPerm116 = fTemp152;
																																												self.fTempPerm117 = fTemp153;
																																												self.fTempPerm118 = fTemp154;
																																												self.fTempPerm119 = fTemp155;
																																												self.fTempPerm120 = fTemp156;
																																												self.fTempPerm121 = fTemp157;
																																												self.fTempPerm122 = fTemp158;
																																												self.fTempPerm123 = fTemp159;
																																												self.fTempPerm124 = fTemp160;
																																												self.fTempPerm125 = fTemp161;
																																												self.fTempPerm126 = fTemp162;
																																												self.fTempPerm127 = fTemp163;
																																												self.fTempPerm128 = fTemp164;
																																												self.fTempPerm129 = fTemp165;
																																												self.fTempPerm130 = fTemp166;
																																												self.fTempPerm131 = fTemp167;
																																												self.fTempPerm132 = fTemp168;
																																												self.fTempPerm133 = fTemp169;
																																												self.fTempPerm134 = fTemp170;
																																												self.fTempPerm135 = fTemp171;
																																												self.fTempPerm136 = fTemp172;
																																												self.fTempPerm137 = fTemp173;
																																												self.fTempPerm138 = fTemp174;
																																												self.fTempPerm139 = fTemp175;
																																												self.fTempPerm140 = fTemp176;
																																												self.fTempPerm141 = fTemp177;
																																												self.fTempPerm142 = fTemp178;
																																												self.fTempPerm143 = fTemp179;
																																												self.fTempPerm144 = fTemp180;
																																												self.fTempPerm145 = fTemp181;
																																												self.fTempPerm146 = fTemp182;
																																												self.fTempPerm147 = fTemp183;
																																												self.fTempPerm148 = fTemp184;
																																												self.fTempPerm149 = fTemp185;
																																												self.fTempPerm150 = fTemp186;
																																												self.fTempPerm151 = fTemp187;
																																												self.fTempPerm152 = fTemp188;
																																												self.fTempPerm153 = fTemp189;
																																												self.fTempPerm154 = fTemp190;
																																												self.fTempPerm155 = fTemp191;
																																												self.fTempPerm156 = fTemp192;
																																												self.fTempPerm157 = fTemp193;
																																												self.fTempPerm158 = fTemp194;
																																												self.fTempPerm159 = fTemp195;
																																												self.fTempPerm160 = fTemp198;
																																												self.fTempPerm161 = fTemp199;
																																											}

}

