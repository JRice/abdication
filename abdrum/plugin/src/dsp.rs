/* ------------------------------------------------------------
name: "ABDrum"
Code generated with Faust 2.70.3 (https://faust.grame.fr)
Compilation options: -lang rust -ct 1 -cn VoiceDsp -es 1 -mcd 16 -mdd 1024 -mdy 33 -single -ftz 0
------------------------------------------------------------ */

static mut fVoiceDspSIG0Wave0: [F32;164] = [1.402,2.0216,0.8095,1.255,1.2416,0.8105,1.2692,0.6545,1.5366,0.5419,1.3929,0.6378,0.5266,0.9656,0.7093,0.9259,0.6693,0.5651,0.5573,0.74,0.4078,0.5147,0.6403,0.5399,0.4848,0.4498,0.72,0.6251,0.6809,0.6341,0.8882,0.5196,0.7181,0.6129,0.5692,0.5459,0.5966,0.5116,0.5447,0.4685,0.7657,0.5253,0.605,0.8504,0.5213,0.3723,0.5279,1.5628,0.7337,0.5128,0.963,0.4205,0.7103,0.5264,0.4384,1.4154,0.4457,0.3772,1.6162,0.8743,3.6906,1.809,0.7174,0.9687,0.8893,1.2303,0.8873,1.8144,1.116,1.3276,1.2991,1.2458,1.0186,2.1076,1.2372,2.6622,0.6217,0.945,0.5288,0.6136,0.7369,0.8469,1.3241,0.9494,0.5912,0.5678,0.7537,0.7332,0.8347,1.404,1.0086,0.8693,0.9444,1.8899,1.7237,1.1663,0.9432,1.4018,0.7842,3.5587,2.4291,1.5232,1.0716,1.1894,0.6162,1.3279,0.8592,1.009,1.2619,0.7729,2.0267,2.2426,1.0762,1.452,1.346,2.2397,2.1081,1.6794,1.2861,4.2952,2.9563,2.0925,2.2027,1.0522,0.803,1.3659,1.7794,1.0189,2.2548,2.1778,1.9621,1.0396,1.4778,1.5363,0.7938,0.6799,1.1604,2.1864,0.9119,0.8873,1.3662,1.0248,1.3478,0.8567,0.9916,0.8439,2.8251,1.0091,1.2657,2.4727,3.5052,3.6422,2.3305,1.6641,2.3916,3.947,4.989,2.0162,1.8653,1.246,1.1458,0.982,1.5805,1.6189];

pub struct VoiceDspSIG0 {
	fVoiceDspSIG0Wave0_idx: i32,
}

impl VoiceDspSIG0 {
	
	fn get_num_inputsVoiceDspSIG0(&self) -> i32 {
		return 0;
	}
	fn get_num_outputsVoiceDspSIG0(&self) -> i32 {
		return 1;
	}
	
	fn instance_initVoiceDspSIG0(&mut self, sample_rate: i32) {
		self.fVoiceDspSIG0Wave0_idx = 0;
	}
	
	fn fillVoiceDspSIG0(&mut self, count: i32, table: &mut[F32]) {
		for i1 in 0..count {
			table[i1 as usize] = unsafe { fVoiceDspSIG0Wave0[self.fVoiceDspSIG0Wave0_idx as usize] };
			self.fVoiceDspSIG0Wave0_idx = (i32::wrapping_add(1, self.fVoiceDspSIG0Wave0_idx)) % 164;
		}
	}

}


pub fn newVoiceDspSIG0() -> VoiceDspSIG0 { 
	VoiceDspSIG0 {
		fVoiceDspSIG0Wave0_idx: 0,
	}
}
fn VoiceDsp_faustpower4_f(value: F32) -> F32 {
	return value * value * value * value;
}
fn VoiceDsp_faustpower2_f(value: F32) -> F32 {
	return value * value;
}
static mut ftbl0VoiceDspSIG0: [F32;164] = [0.0;164];

#[cfg_attr(feature = "default-boxed", derive(default_boxed::DefaultBoxed))]
#[repr(C)]
pub struct VoiceDsp {
	fButton0: F32,
	fVec0: [F32;2],
	fSampleRate: i32,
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
	fHslider9: F32,
	fRec10: [F32;2],
	fHslider10: F32,
	fRec11: [F32;2],
	fConst3: F32,
	fHslider11: F32,
	fRec12: [F32;2],
	fHslider12: F32,
	fRec13: [F32;2],
	fHslider13: F32,
	fRec14: [F32;2],
	fHslider14: F32,
	fRec15: [F32;2],
	fHslider15: F32,
	fConst4: F32,
	iTempPerm0: i32,
	fTempPerm1: F32,
	fHslider16: F32,
	fHslider17: F32,
	fHslider18: F32,
	fHslider19: F32,
	fHslider20: F32,
	fHslider21: F32,
	fEntry0: F32,
	fHslider22: F32,
	fHslider23: F32,
	fTempPerm2: F32,
	fRec16: [F32;2],
	fTempPerm3: F32,
	fHslider24: F32,
	fRec17: [F32;2],
	fHslider25: F32,
	fRec18: [F32;2],
	fHslider26: F32,
	fRec19: [F32;2],
	fHslider27: F32,
	fRec20: [F32;2],
	fHslider28: F32,
	fRec21: [F32;2],
	fHslider29: F32,
	fRec22: [F32;2],
	fConst5: F32,
	fHslider30: F32,
	fRec24: [F32;2],
	fHslider31: F32,
	fRec25: [F32;2],
	fHslider32: F32,
	fRec26: [F32;2],
	fHslider33: F32,
	fRec27: [F32;2],
	fHslider34: F32,
	fRec28: [F32;2],
	fHslider35: F32,
	fRec29: [F32;2],
	fHslider36: F32,
	fRec30: [F32;2],
	fHslider37: F32,
	fRec31: [F32;2],
	fConst6: F32,
	fHslider38: F32,
	fRec32: [F32;2],
	fHslider39: F32,
	fRec33: [F32;2],
	fHslider40: F32,
	fRec34: [F32;2],
	fHslider41: F32,
	fRec35: [F32;2],
	fHslider42: F32,
	fRec36: [F32;2],
	fHslider43: F32,
	fRec37: [F32;2],
	fRec38: [F32;2],
	fTempPerm4: F32,
	fCheckbox0: F32,
	fHslider44: F32,
	fRec39: [F32;2],
	fHslider45: F32,
	fRec40: [F32;2],
	fHslider46: F32,
	fRec41: [F32;2],
	fTempPerm5: F32,
	fRec23: [F32;2],
	fTempPerm6: F32,
	fHslider47: F32,
	fRec42: [F32;2],
	fTempPerm7: F32,
	fTempPerm8: F32,
	fTempPerm9: F32,
	fTempPerm10: F32,
	fVec1: [F32;2],
	fConst7: F32,
	fTempPerm11: F32,
	fTempPerm12: F32,
	fTempPerm13: F32,
	fHslider48: F32,
	fRec43: [F32;2],
	fHslider49: F32,
	fRec44: [F32;2],
	fTempPerm14: F32,
	fTempPerm15: F32,
	fHslider50: F32,
	fRec45: [F32;2],
	fHslider51: F32,
	fRec46: [F32;2],
	fTempPerm16: F32,
	fTempPerm17: F32,
	fTempPerm18: F32,
	fTempPerm19: F32,
	fTempPerm20: F32,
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
	fTempPerm33: F32,
	fTempPerm34: F32,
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
	fTempPerm72: F32,
	fTempPerm73: F32,
	fTempPerm74: F32,
	fTempPerm75: F32,
	fTempPerm76: F32,
	fTempPerm77: F32,
	fTempPerm78: F32,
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
	fRec47: [F32;2],
	fRec48: [F32;2],
	fTempPerm92: F32,
	fTempPerm93: F32,
	fTempPerm94: F32,
	fTempPerm95: F32,
	fRec50: [F32;2],
	fRec51: [F32;2],
	fTempPerm96: F32,
	fRec52: [F32;2],
	fTempPerm97: F32,
	fVec2: [F32;2],
	fTempPerm98: F32,
	fTempPerm99: F32,
	fTempPerm100: F32,
	fRec49: [F32;2],
	fTempPerm101: F32,
	fHslider52: F32,
	fRec53: [F32;2],
	fHslider53: F32,
	fRec54: [F32;2],
	fTempPerm102: F32,
	fTempPerm103: F32,
	fTempPerm104: F32,
	fTempPerm105: F32,
	fTempPerm106: F32,
	iTempPerm107: i32,
	fTempPerm108: F32,
	fTempPerm109: F32,
	fTempPerm110: F32,
	fRec55: [F32;2],
	fTempPerm111: F32,
	fTempPerm112: F32,
	fRec56: [F32;2],
	fTempPerm113: F32,
	fTempPerm114: F32,
	fTempPerm115: F32,
	iRec58: [i32;2],
	fRec57: [F32;4],
	fRec59: [F32;2],
	fRec60: [F32;2],
	fTempPerm116: F32,
	fTempPerm117: F32,
	fTempPerm118: F32,
	fRec64: [F32;2],
	fRec65: [F32;2],
	fConst8: F32,
	fTempPerm119: F32,
	fTempPerm120: F32,
	fTempPerm121: F32,
	fTempPerm122: F32,
	fTempPerm123: F32,
	fTempPerm124: F32,
	fTempPerm125: F32,
	fTempPerm126: F32,
	fTempPerm127: F32,
	fTempPerm128: F32,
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
	fTempPerm160: F32,
	fTempPerm161: F32,
	fTempPerm162: F32,
	fTempPerm163: F32,
	fTempPerm164: F32,
	fTempPerm165: F32,
	fTempPerm166: F32,
	fTempPerm167: F32,
	fTempPerm168: F32,
	fRec61: [F32;2],
	fTempPerm169: F32,
	fRec62: [F32;2],
	fTempPerm170: F32,
	fTempPerm171: F32,
	fHslider54: F32,
	fRec66: [F32;2],
	fHslider55: F32,
	fRec67: [F32;2],
	fHslider56: F32,
	fRec68: [F32;2],
	fHslider57: F32,
	fRec70: [F32;2],
	fHslider58: F32,
	fRec71: [F32;2],
	fEntry1: F32,
	fEntry2: F32,
	fHslider59: F32,
	fRec72: [F32;2],
	fHslider60: F32,
	fRec73: [F32;2],
	fConst9: F32,
	fVec3: [F32;2],
	fRec69: [F32;2],
	fHslider61: F32,
	fRec74: [F32;2],
	fHslider62: F32,
	fRec75: [F32;2],
	fHslider63: F32,
	fRec76: [F32;2],
	fHslider64: F32,
	fRec78: [F32;2],
	fHslider65: F32,
	fRec79: [F32;2],
	fEntry3: F32,
	fEntry4: F32,
	fHslider66: F32,
	fRec80: [F32;2],
	fHslider67: F32,
	fRec81: [F32;2],
	fVec4: [F32;2],
	fRec77: [F32;2],
	fHslider68: F32,
	fRec82: [F32;2],
	fHslider69: F32,
	fRec83: [F32;2],
	fHslider70: F32,
	fRec84: [F32;2],
	fHslider71: F32,
	fRec85: [F32;2],
	fHslider72: F32,
	fRec86: [F32;2],
	fHslider73: F32,
	fRec87: [F32;2],
	fConst10: F32,
	fConst11: F32,
	fHslider74: F32,
	fRec88: [F32;2],
	fHslider75: F32,
	fRec89: [F32;2],
	fHslider76: F32,
	fRec90: [F32;2],
	fHslider77: F32,
	fRec91: [F32;2],
	fHslider78: F32,
	fRec92: [F32;2],
	fHslider79: F32,
	fRec93: [F32;2],
	fHslider80: F32,
	fRec94: [F32;2],
	fHslider81: F32,
	fRec95: [F32;2],
	fHslider82: F32,
	fRec96: [F32;2],
	fHslider83: F32,
	fRec97: [F32;2],
	fHslider84: F32,
	fRec98: [F32;2],
	fTempPerm172: F32,
	fTempPerm173: F32,
	fTempPerm174: F32,
	fRec99: [F32;2],
	fTempPerm175: F32,
	fHslider85: F32,
	fRec100: [F32;2],
	fHslider86: F32,
	fRec101: [F32;2],
	fHslider87: F32,
	fRec102: [F32;2],
	fConst12: F32,
	fHslider88: F32,
	fRec103: [F32;2],
	fHslider89: F32,
	fRec104: [F32;2],
	fHslider90: F32,
	fRec105: [F32;2],
	fHslider91: F32,
	fRec106: [F32;2],
	fHslider92: F32,
	fRec107: [F32;2],
	fHslider93: F32,
	fRec108: [F32;2],
	fHslider94: F32,
	fRec109: [F32;2],
	fHslider95: F32,
	fRec110: [F32;2],
	fHslider96: F32,
	fRec111: [F32;2],
	fHslider97: F32,
	fRec112: [F32;2],
	fHslider98: F32,
	fRec113: [F32;2],
	fHslider99: F32,
	fRec114: [F32;2],
	fHslider100: F32,
	fRec115: [F32;2],
	fHslider101: F32,
	fRec116: [F32;2],
	fEntry5: F32,
	fHslider102: F32,
	fRec117: [F32;2],
	fHslider103: F32,
	fRec118: [F32;2],
	fHslider104: F32,
	fRec119: [F32;2],
	fHslider105: F32,
	fRec120: [F32;2],
	fEntry6: F32,
	fHslider106: F32,
	fRec121: [F32;2],
	fHslider107: F32,
	fRec122: [F32;2],
	fHslider108: F32,
	fRec123: [F32;2],
	fHslider109: F32,
	fRec124: [F32;2],
	fHslider110: F32,
	fRec125: [F32;2],
	fHslider111: F32,
	fRec126: [F32;2],
	fHslider112: F32,
	fRec127: [F32;2],
	fHslider113: F32,
	fRec128: [F32;2],
	fHslider114: F32,
	fRec129: [F32;2],
	fHslider115: F32,
	fRec130: [F32;2],
	fHslider116: F32,
	fRec131: [F32;2],
	fHslider117: F32,
	fRec132: [F32;2],
	fHslider118: F32,
	fRec133: [F32;2],
	fHslider119: F32,
	fRec134: [F32;2],
	fHslider120: F32,
	fRec135: [F32;2],
	fHslider121: F32,
	fRec136: [F32;2],
	fHslider122: F32,
	fRec137: [F32;2],
	fHslider123: F32,
	fRec138: [F32;2],
	fEntry7: F32,
	fHslider124: F32,
	fRec139: [F32;2],
	fHslider125: F32,
	fRec140: [F32;2],
	fHslider126: F32,
	fRec141: [F32;2],
	fHslider127: F32,
	fRec142: [F32;2],
}

impl FaustDsp for VoiceDsp {
	type T = F32;
		
	fn new() -> VoiceDsp { 
		VoiceDsp {
			fButton0: 0.0,
			fVec0: [0.0;2],
			fSampleRate: 0,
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
			fHslider9: 0.0,
			fRec10: [0.0;2],
			fHslider10: 0.0,
			fRec11: [0.0;2],
			fConst3: 0.0,
			fHslider11: 0.0,
			fRec12: [0.0;2],
			fHslider12: 0.0,
			fRec13: [0.0;2],
			fHslider13: 0.0,
			fRec14: [0.0;2],
			fHslider14: 0.0,
			fRec15: [0.0;2],
			fHslider15: 0.0,
			fConst4: 0.0,
			iTempPerm0: 0,
			fTempPerm1: 0.0,
			fHslider16: 0.0,
			fHslider17: 0.0,
			fHslider18: 0.0,
			fHslider19: 0.0,
			fHslider20: 0.0,
			fHslider21: 0.0,
			fEntry0: 0.0,
			fHslider22: 0.0,
			fHslider23: 0.0,
			fTempPerm2: 0.0,
			fRec16: [0.0;2],
			fTempPerm3: 0.0,
			fHslider24: 0.0,
			fRec17: [0.0;2],
			fHslider25: 0.0,
			fRec18: [0.0;2],
			fHslider26: 0.0,
			fRec19: [0.0;2],
			fHslider27: 0.0,
			fRec20: [0.0;2],
			fHslider28: 0.0,
			fRec21: [0.0;2],
			fHslider29: 0.0,
			fRec22: [0.0;2],
			fConst5: 0.0,
			fHslider30: 0.0,
			fRec24: [0.0;2],
			fHslider31: 0.0,
			fRec25: [0.0;2],
			fHslider32: 0.0,
			fRec26: [0.0;2],
			fHslider33: 0.0,
			fRec27: [0.0;2],
			fHslider34: 0.0,
			fRec28: [0.0;2],
			fHslider35: 0.0,
			fRec29: [0.0;2],
			fHslider36: 0.0,
			fRec30: [0.0;2],
			fHslider37: 0.0,
			fRec31: [0.0;2],
			fConst6: 0.0,
			fHslider38: 0.0,
			fRec32: [0.0;2],
			fHslider39: 0.0,
			fRec33: [0.0;2],
			fHslider40: 0.0,
			fRec34: [0.0;2],
			fHslider41: 0.0,
			fRec35: [0.0;2],
			fHslider42: 0.0,
			fRec36: [0.0;2],
			fHslider43: 0.0,
			fRec37: [0.0;2],
			fRec38: [0.0;2],
			fTempPerm4: 0.0,
			fCheckbox0: 0.0,
			fHslider44: 0.0,
			fRec39: [0.0;2],
			fHslider45: 0.0,
			fRec40: [0.0;2],
			fHslider46: 0.0,
			fRec41: [0.0;2],
			fTempPerm5: 0.0,
			fRec23: [0.0;2],
			fTempPerm6: 0.0,
			fHslider47: 0.0,
			fRec42: [0.0;2],
			fTempPerm7: 0.0,
			fTempPerm8: 0.0,
			fTempPerm9: 0.0,
			fTempPerm10: 0.0,
			fVec1: [0.0;2],
			fConst7: 0.0,
			fTempPerm11: 0.0,
			fTempPerm12: 0.0,
			fTempPerm13: 0.0,
			fHslider48: 0.0,
			fRec43: [0.0;2],
			fHslider49: 0.0,
			fRec44: [0.0;2],
			fTempPerm14: 0.0,
			fTempPerm15: 0.0,
			fHslider50: 0.0,
			fRec45: [0.0;2],
			fHslider51: 0.0,
			fRec46: [0.0;2],
			fTempPerm16: 0.0,
			fTempPerm17: 0.0,
			fTempPerm18: 0.0,
			fTempPerm19: 0.0,
			fTempPerm20: 0.0,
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
			fTempPerm33: 0.0,
			fTempPerm34: 0.0,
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
			fTempPerm72: 0.0,
			fTempPerm73: 0.0,
			fTempPerm74: 0.0,
			fTempPerm75: 0.0,
			fTempPerm76: 0.0,
			fTempPerm77: 0.0,
			fTempPerm78: 0.0,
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
			fRec47: [0.0;2],
			fRec48: [0.0;2],
			fTempPerm92: 0.0,
			fTempPerm93: 0.0,
			fTempPerm94: 0.0,
			fTempPerm95: 0.0,
			fRec50: [0.0;2],
			fRec51: [0.0;2],
			fTempPerm96: 0.0,
			fRec52: [0.0;2],
			fTempPerm97: 0.0,
			fVec2: [0.0;2],
			fTempPerm98: 0.0,
			fTempPerm99: 0.0,
			fTempPerm100: 0.0,
			fRec49: [0.0;2],
			fTempPerm101: 0.0,
			fHslider52: 0.0,
			fRec53: [0.0;2],
			fHslider53: 0.0,
			fRec54: [0.0;2],
			fTempPerm102: 0.0,
			fTempPerm103: 0.0,
			fTempPerm104: 0.0,
			fTempPerm105: 0.0,
			fTempPerm106: 0.0,
			iTempPerm107: 0,
			fTempPerm108: 0.0,
			fTempPerm109: 0.0,
			fTempPerm110: 0.0,
			fRec55: [0.0;2],
			fTempPerm111: 0.0,
			fTempPerm112: 0.0,
			fRec56: [0.0;2],
			fTempPerm113: 0.0,
			fTempPerm114: 0.0,
			fTempPerm115: 0.0,
			iRec58: [0;2],
			fRec57: [0.0;4],
			fRec59: [0.0;2],
			fRec60: [0.0;2],
			fTempPerm116: 0.0,
			fTempPerm117: 0.0,
			fTempPerm118: 0.0,
			fRec64: [0.0;2],
			fRec65: [0.0;2],
			fConst8: 0.0,
			fTempPerm119: 0.0,
			fTempPerm120: 0.0,
			fTempPerm121: 0.0,
			fTempPerm122: 0.0,
			fTempPerm123: 0.0,
			fTempPerm124: 0.0,
			fTempPerm125: 0.0,
			fTempPerm126: 0.0,
			fTempPerm127: 0.0,
			fTempPerm128: 0.0,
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
			fTempPerm160: 0.0,
			fTempPerm161: 0.0,
			fTempPerm162: 0.0,
			fTempPerm163: 0.0,
			fTempPerm164: 0.0,
			fTempPerm165: 0.0,
			fTempPerm166: 0.0,
			fTempPerm167: 0.0,
			fTempPerm168: 0.0,
			fRec61: [0.0;2],
			fTempPerm169: 0.0,
			fRec62: [0.0;2],
			fTempPerm170: 0.0,
			fTempPerm171: 0.0,
			fHslider54: 0.0,
			fRec66: [0.0;2],
			fHslider55: 0.0,
			fRec67: [0.0;2],
			fHslider56: 0.0,
			fRec68: [0.0;2],
			fHslider57: 0.0,
			fRec70: [0.0;2],
			fHslider58: 0.0,
			fRec71: [0.0;2],
			fEntry1: 0.0,
			fEntry2: 0.0,
			fHslider59: 0.0,
			fRec72: [0.0;2],
			fHslider60: 0.0,
			fRec73: [0.0;2],
			fConst9: 0.0,
			fVec3: [0.0;2],
			fRec69: [0.0;2],
			fHslider61: 0.0,
			fRec74: [0.0;2],
			fHslider62: 0.0,
			fRec75: [0.0;2],
			fHslider63: 0.0,
			fRec76: [0.0;2],
			fHslider64: 0.0,
			fRec78: [0.0;2],
			fHslider65: 0.0,
			fRec79: [0.0;2],
			fEntry3: 0.0,
			fEntry4: 0.0,
			fHslider66: 0.0,
			fRec80: [0.0;2],
			fHslider67: 0.0,
			fRec81: [0.0;2],
			fVec4: [0.0;2],
			fRec77: [0.0;2],
			fHslider68: 0.0,
			fRec82: [0.0;2],
			fHslider69: 0.0,
			fRec83: [0.0;2],
			fHslider70: 0.0,
			fRec84: [0.0;2],
			fHslider71: 0.0,
			fRec85: [0.0;2],
			fHslider72: 0.0,
			fRec86: [0.0;2],
			fHslider73: 0.0,
			fRec87: [0.0;2],
			fConst10: 0.0,
			fConst11: 0.0,
			fHslider74: 0.0,
			fRec88: [0.0;2],
			fHslider75: 0.0,
			fRec89: [0.0;2],
			fHslider76: 0.0,
			fRec90: [0.0;2],
			fHslider77: 0.0,
			fRec91: [0.0;2],
			fHslider78: 0.0,
			fRec92: [0.0;2],
			fHslider79: 0.0,
			fRec93: [0.0;2],
			fHslider80: 0.0,
			fRec94: [0.0;2],
			fHslider81: 0.0,
			fRec95: [0.0;2],
			fHslider82: 0.0,
			fRec96: [0.0;2],
			fHslider83: 0.0,
			fRec97: [0.0;2],
			fHslider84: 0.0,
			fRec98: [0.0;2],
			fTempPerm172: 0.0,
			fTempPerm173: 0.0,
			fTempPerm174: 0.0,
			fRec99: [0.0;2],
			fTempPerm175: 0.0,
			fHslider85: 0.0,
			fRec100: [0.0;2],
			fHslider86: 0.0,
			fRec101: [0.0;2],
			fHslider87: 0.0,
			fRec102: [0.0;2],
			fConst12: 0.0,
			fHslider88: 0.0,
			fRec103: [0.0;2],
			fHslider89: 0.0,
			fRec104: [0.0;2],
			fHslider90: 0.0,
			fRec105: [0.0;2],
			fHslider91: 0.0,
			fRec106: [0.0;2],
			fHslider92: 0.0,
			fRec107: [0.0;2],
			fHslider93: 0.0,
			fRec108: [0.0;2],
			fHslider94: 0.0,
			fRec109: [0.0;2],
			fHslider95: 0.0,
			fRec110: [0.0;2],
			fHslider96: 0.0,
			fRec111: [0.0;2],
			fHslider97: 0.0,
			fRec112: [0.0;2],
			fHslider98: 0.0,
			fRec113: [0.0;2],
			fHslider99: 0.0,
			fRec114: [0.0;2],
			fHslider100: 0.0,
			fRec115: [0.0;2],
			fHslider101: 0.0,
			fRec116: [0.0;2],
			fEntry5: 0.0,
			fHslider102: 0.0,
			fRec117: [0.0;2],
			fHslider103: 0.0,
			fRec118: [0.0;2],
			fHslider104: 0.0,
			fRec119: [0.0;2],
			fHslider105: 0.0,
			fRec120: [0.0;2],
			fEntry6: 0.0,
			fHslider106: 0.0,
			fRec121: [0.0;2],
			fHslider107: 0.0,
			fRec122: [0.0;2],
			fHslider108: 0.0,
			fRec123: [0.0;2],
			fHslider109: 0.0,
			fRec124: [0.0;2],
			fHslider110: 0.0,
			fRec125: [0.0;2],
			fHslider111: 0.0,
			fRec126: [0.0;2],
			fHslider112: 0.0,
			fRec127: [0.0;2],
			fHslider113: 0.0,
			fRec128: [0.0;2],
			fHslider114: 0.0,
			fRec129: [0.0;2],
			fHslider115: 0.0,
			fRec130: [0.0;2],
			fHslider116: 0.0,
			fRec131: [0.0;2],
			fHslider117: 0.0,
			fRec132: [0.0;2],
			fHslider118: 0.0,
			fRec133: [0.0;2],
			fHslider119: 0.0,
			fRec134: [0.0;2],
			fHslider120: 0.0,
			fRec135: [0.0;2],
			fHslider121: 0.0,
			fRec136: [0.0;2],
			fHslider122: 0.0,
			fRec137: [0.0;2],
			fHslider123: 0.0,
			fRec138: [0.0;2],
			fEntry7: 0.0,
			fHslider124: 0.0,
			fRec139: [0.0;2],
			fHslider125: 0.0,
			fRec140: [0.0;2],
			fHslider126: 0.0,
			fRec141: [0.0;2],
			fHslider127: 0.0,
			fRec142: [0.0;2],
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
		m.declare("drum.lib/name", r"abdrum-layers");
		m.declare("drum.lib/version", r"0.1");
		m.declare("filename", r"plugin-voice.dsp");
		m.declare("filters.lib/dcblocker:author", r"Julius O. Smith III");
		m.declare("filters.lib/dcblocker:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/dcblocker:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/fir:author", r"Julius O. Smith III");
		m.declare("filters.lib/fir:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/fir:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/iir:author", r"Julius O. Smith III");
		m.declare("filters.lib/iir:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/iir:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/lowpass0_highpass1", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/name", r"Faust Filters Library");
		m.declare("filters.lib/pole:author", r"Julius O. Smith III");
		m.declare("filters.lib/pole:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/pole:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/svf:author", r"Oleg Nesterov");
		m.declare("filters.lib/svf:copyright", r"Copyright (C) 2020 Oleg Nesterov <oleg@redhat.com>");
		m.declare("filters.lib/svf:license", r"MIT-style STK-4.3 license");
		m.declare("filters.lib/version", r"1.3.0");
		m.declare("filters.lib/zero:author", r"Julius O. Smith III");
		m.declare("filters.lib/zero:copyright", r"Copyright (C) 2003-2019 by Julius O. Smith III <jos@ccrma.stanford.edu>");
		m.declare("filters.lib/zero:license", r"MIT-style STK-4.3 license");
		m.declare("maths.lib/author", r"GRAME");
		m.declare("maths.lib/copyright", r"GRAME");
		m.declare("maths.lib/license", r"LGPL with exception");
		m.declare("maths.lib/name", r"Faust Math Library");
		m.declare("maths.lib/version", r"2.7.0");
		m.declare("name", r"ABDrum");
		m.declare("noises.lib/name", r"Faust Noise Generator Library");
		m.declare("noises.lib/version", r"1.4.0");
		m.declare("platform.lib/name", r"Generic Platform Library");
		m.declare("platform.lib/version", r"1.3.0");
		m.declare("routes.lib/name", r"Faust Signal Routing Library");
		m.declare("routes.lib/version", r"1.2.0");
		m.declare("signals.lib/name", r"Faust Signal Routing Library");
		m.declare("signals.lib/version", r"1.5.0");
	}

	fn get_sample_rate(&self) -> i32 {
		return self.fSampleRate;
	}
	fn get_num_inputs(&self) -> i32 {
		return 0;
	}
	fn get_num_outputs(&self) -> i32 {
		return 31;
	}
	
	fn class_init(sample_rate: i32) {
		let mut sig0: VoiceDspSIG0 = newVoiceDspSIG0();
		sig0.instance_initVoiceDspSIG0(sample_rate);
		sig0.fillVoiceDspSIG0(164, unsafe { &mut ftbl0VoiceDspSIG0 });
	}
	fn instance_reset_params(&mut self) {
		self.fButton0 = 0.0;
		self.fHslider0 = 0.0;
		self.fHslider1 = 0.383;
		self.fHslider2 = 3e+02;
		self.fHslider3 = 0.0;
		self.fHslider4 = 0.5;
		self.fHslider5 = 0.8;
		self.fHslider6 = 0.5;
		self.fHslider7 = 0.25;
		self.fHslider8 = 0.0;
		self.fHslider9 = 0.0;
		self.fHslider10 = 7e+02;
		self.fHslider11 = 0.0;
		self.fHslider12 = 0.3;
		self.fHslider13 = 0.0;
		self.fHslider14 = 0.0;
		self.fHslider15 = 0.0;
		self.fHslider16 = 0.0;
		self.fHslider17 = 0.0;
		self.fHslider18 = 0.0;
		self.fHslider19 = 0.0;
		self.fHslider20 = 0.0;
		self.fHslider21 = 0.0;
		self.fEntry0 = 0.0;
		self.fHslider22 = 0.0;
		self.fHslider23 = 0.0;
		self.fHslider24 = 0.0;
		self.fHslider25 = 0.6;
		self.fHslider26 = 0.0;
		self.fHslider27 = 0.2;
		self.fHslider28 = 0.0;
		self.fHslider29 = 0.0;
		self.fHslider30 = 0.0;
		self.fHslider31 = 0.0;
		self.fHslider32 = 0.0;
		self.fHslider33 = 0.0;
		self.fHslider34 = 0.0;
		self.fHslider35 = 0.4;
		self.fHslider36 = 0.0;
		self.fHslider37 = 8e+01;
		self.fHslider38 = 0.0;
		self.fHslider39 = 0.333;
		self.fHslider40 = 0.0;
		self.fHslider41 = 4.0;
		self.fHslider42 = 0.0;
		self.fHslider43 = 36.0;
		self.fCheckbox0 = 0.0;
		self.fHslider44 = 0.0;
		self.fHslider45 = 5e+01;
		self.fHslider46 = 261.6256;
		self.fHslider47 = 0.8;
		self.fHslider48 = 0.0;
		self.fHslider49 = 0.3;
		self.fHslider50 = 0.0;
		self.fHslider51 = 2.0;
		self.fHslider52 = 0.0;
		self.fHslider53 = 0.0;
		self.fHslider54 = 0.0;
		self.fHslider55 = 0.6;
		self.fHslider56 = 0.0;
		self.fHslider57 = 0.0;
		self.fHslider58 = 2e+03;
		self.fEntry1 = 0.0;
		self.fEntry2 = 1.0;
		self.fHslider59 = 0.0;
		self.fHslider60 = 0.0;
		self.fHslider61 = 0.0;
		self.fHslider62 = 0.6;
		self.fHslider63 = 0.0;
		self.fHslider64 = 0.0;
		self.fHslider65 = 2e+03;
		self.fEntry3 = 2.0;
		self.fEntry4 = 1.0;
		self.fHslider66 = 0.0;
		self.fHslider67 = 0.0;
		self.fHslider68 = 0.0;
		self.fHslider69 = 0.0;
		self.fHslider70 = 0.0;
		self.fHslider71 = 0.0;
		self.fHslider72 = 0.0;
		self.fHslider73 = 0.5;
		self.fHslider74 = 0.0;
		self.fHslider75 = 0.0;
		self.fHslider76 = 0.0;
		self.fHslider77 = 0.0;
		self.fHslider78 = 2.5e+02;
		self.fHslider79 = 0.0;
		self.fHslider80 = 0.2;
		self.fHslider81 = 0.0;
		self.fHslider82 = 0.31;
		self.fHslider83 = 0.0;
		self.fHslider84 = 0.0;
		self.fHslider85 = 0.0;
		self.fHslider86 = 0.6;
		self.fHslider87 = 0.0;
		self.fHslider88 = 0.0;
		self.fHslider89 = 0.0;
		self.fHslider90 = 0.0;
		self.fHslider91 = 0.3;
		self.fHslider92 = 0.0;
		self.fHslider93 = 0.0;
		self.fHslider94 = 0.0;
		self.fHslider95 = 0.2;
		self.fHslider96 = 0.0;
		self.fHslider97 = 4e+02;
		self.fHslider98 = 0.0;
		self.fHslider99 = 0.4;
		self.fHslider100 = 0.0;
		self.fHslider101 = 0.5;
		self.fEntry5 = 0.0;
		self.fHslider102 = 0.0;
		self.fHslider103 = 0.2;
		self.fHslider104 = 0.0;
		self.fHslider105 = 2.5e+03;
		self.fEntry6 = 0.0;
		self.fHslider106 = 0.0;
		self.fHslider107 = 0.0;
		self.fHslider108 = 0.0;
		self.fHslider109 = 0.0;
		self.fHslider110 = 0.0;
		self.fHslider111 = 0.0;
		self.fHslider112 = 0.0;
		self.fHslider113 = 1.0;
		self.fHslider114 = 0.0;
		self.fHslider115 = 0.3;
		self.fHslider116 = 0.0;
		self.fHslider117 = 3e+02;
		self.fHslider118 = 0.0;
		self.fHslider119 = 0.0;
		self.fHslider120 = 0.0;
		self.fHslider121 = 0.0;
		self.fHslider122 = 0.0;
		self.fHslider123 = 0.0;
		self.fEntry7 = 0.0;
		self.fHslider124 = 0.0;
		self.fHslider125 = 0.5;
		self.fHslider126 = 0.0;
		self.fHslider127 = 0.5;
	}
	fn instance_clear(&mut self) {
		for l0 in 0..2 {
			self.fVec0[l0 as usize] = 0.0;
		}
		for l1 in 0..2 {
			self.fRec0[l1 as usize] = 0.0;
		}
		for l2 in 0..2 {
			self.fRec1[l2 as usize] = 0.0;
		}
		for l3 in 0..2 {
			self.fRec2[l3 as usize] = 0.0;
		}
		for l4 in 0..2 {
			self.fRec3[l4 as usize] = 0.0;
		}
		for l5 in 0..2 {
			self.iRec4[l5 as usize] = 0;
		}
		for l6 in 0..2 {
			self.fRec5[l6 as usize] = 0.0;
		}
		for l7 in 0..2 {
			self.fRec6[l7 as usize] = 0.0;
		}
		for l8 in 0..2 {
			self.fRec7[l8 as usize] = 0.0;
		}
		for l9 in 0..2 {
			self.iRec8[l9 as usize] = 0;
		}
		for l10 in 0..2 {
			self.fRec9[l10 as usize] = 0.0;
		}
		for l11 in 0..2 {
			self.fRec10[l11 as usize] = 0.0;
		}
		for l12 in 0..2 {
			self.fRec11[l12 as usize] = 0.0;
		}
		for l13 in 0..2 {
			self.fRec12[l13 as usize] = 0.0;
		}
		for l14 in 0..2 {
			self.fRec13[l14 as usize] = 0.0;
		}
		for l15 in 0..2 {
			self.fRec14[l15 as usize] = 0.0;
		}
		for l16 in 0..2 {
			self.fRec15[l16 as usize] = 0.0;
		}
		self.iTempPerm0 = 0;
		self.fTempPerm1 = 0.0;
		self.fTempPerm2 = 0.0;
		for l17 in 0..2 {
			self.fRec16[l17 as usize] = 0.0;
		}
		self.fTempPerm3 = 0.0;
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
			self.fRec24[l24 as usize] = 0.0;
		}
		for l25 in 0..2 {
			self.fRec25[l25 as usize] = 0.0;
		}
		for l26 in 0..2 {
			self.fRec26[l26 as usize] = 0.0;
		}
		for l27 in 0..2 {
			self.fRec27[l27 as usize] = 0.0;
		}
		for l28 in 0..2 {
			self.fRec28[l28 as usize] = 0.0;
		}
		for l29 in 0..2 {
			self.fRec29[l29 as usize] = 0.0;
		}
		for l30 in 0..2 {
			self.fRec30[l30 as usize] = 0.0;
		}
		for l31 in 0..2 {
			self.fRec31[l31 as usize] = 0.0;
		}
		for l32 in 0..2 {
			self.fRec32[l32 as usize] = 0.0;
		}
		for l33 in 0..2 {
			self.fRec33[l33 as usize] = 0.0;
		}
		for l34 in 0..2 {
			self.fRec34[l34 as usize] = 0.0;
		}
		for l35 in 0..2 {
			self.fRec35[l35 as usize] = 0.0;
		}
		for l36 in 0..2 {
			self.fRec36[l36 as usize] = 0.0;
		}
		for l37 in 0..2 {
			self.fRec37[l37 as usize] = 0.0;
		}
		for l38 in 0..2 {
			self.fRec38[l38 as usize] = 0.0;
		}
		self.fTempPerm4 = 0.0;
		for l39 in 0..2 {
			self.fRec39[l39 as usize] = 0.0;
		}
		for l40 in 0..2 {
			self.fRec40[l40 as usize] = 0.0;
		}
		for l41 in 0..2 {
			self.fRec41[l41 as usize] = 0.0;
		}
		self.fTempPerm5 = 0.0;
		for l42 in 0..2 {
			self.fRec23[l42 as usize] = 0.0;
		}
		self.fTempPerm6 = 0.0;
		for l43 in 0..2 {
			self.fRec42[l43 as usize] = 0.0;
		}
		self.fTempPerm7 = 0.0;
		self.fTempPerm8 = 0.0;
		self.fTempPerm9 = 0.0;
		self.fTempPerm10 = 0.0;
		for l44 in 0..2 {
			self.fVec1[l44 as usize] = 0.0;
		}
		self.fTempPerm11 = 0.0;
		self.fTempPerm12 = 0.0;
		self.fTempPerm13 = 0.0;
		for l45 in 0..2 {
			self.fRec43[l45 as usize] = 0.0;
		}
		for l46 in 0..2 {
			self.fRec44[l46 as usize] = 0.0;
		}
		self.fTempPerm14 = 0.0;
		self.fTempPerm15 = 0.0;
		for l47 in 0..2 {
			self.fRec45[l47 as usize] = 0.0;
		}
		for l48 in 0..2 {
			self.fRec46[l48 as usize] = 0.0;
		}
		self.fTempPerm16 = 0.0;
		self.fTempPerm17 = 0.0;
		self.fTempPerm18 = 0.0;
		self.fTempPerm19 = 0.0;
		self.fTempPerm20 = 0.0;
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
		self.fTempPerm33 = 0.0;
		self.fTempPerm34 = 0.0;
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
		self.fTempPerm72 = 0.0;
		self.fTempPerm73 = 0.0;
		self.fTempPerm74 = 0.0;
		self.fTempPerm75 = 0.0;
		self.fTempPerm76 = 0.0;
		self.fTempPerm77 = 0.0;
		self.fTempPerm78 = 0.0;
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
		for l49 in 0..2 {
			self.fRec47[l49 as usize] = 0.0;
		}
		for l50 in 0..2 {
			self.fRec48[l50 as usize] = 0.0;
		}
		self.fTempPerm92 = 0.0;
		self.fTempPerm93 = 0.0;
		self.fTempPerm94 = 0.0;
		self.fTempPerm95 = 0.0;
		for l51 in 0..2 {
			self.fRec50[l51 as usize] = 0.0;
		}
		for l52 in 0..2 {
			self.fRec51[l52 as usize] = 0.0;
		}
		self.fTempPerm96 = 0.0;
		for l53 in 0..2 {
			self.fRec52[l53 as usize] = 0.0;
		}
		self.fTempPerm97 = 0.0;
		for l54 in 0..2 {
			self.fVec2[l54 as usize] = 0.0;
		}
		self.fTempPerm98 = 0.0;
		self.fTempPerm99 = 0.0;
		self.fTempPerm100 = 0.0;
		for l55 in 0..2 {
			self.fRec49[l55 as usize] = 0.0;
		}
		self.fTempPerm101 = 0.0;
		for l56 in 0..2 {
			self.fRec53[l56 as usize] = 0.0;
		}
		for l57 in 0..2 {
			self.fRec54[l57 as usize] = 0.0;
		}
		self.fTempPerm102 = 0.0;
		self.fTempPerm103 = 0.0;
		self.fTempPerm104 = 0.0;
		self.fTempPerm105 = 0.0;
		self.fTempPerm106 = 0.0;
		self.iTempPerm107 = 0;
		self.fTempPerm108 = 0.0;
		self.fTempPerm109 = 0.0;
		self.fTempPerm110 = 0.0;
		for l58 in 0..2 {
			self.fRec55[l58 as usize] = 0.0;
		}
		self.fTempPerm111 = 0.0;
		self.fTempPerm112 = 0.0;
		for l59 in 0..2 {
			self.fRec56[l59 as usize] = 0.0;
		}
		self.fTempPerm113 = 0.0;
		self.fTempPerm114 = 0.0;
		self.fTempPerm115 = 0.0;
		for l60 in 0..2 {
			self.iRec58[l60 as usize] = 0;
		}
		for l61 in 0..4 {
			self.fRec57[l61 as usize] = 0.0;
		}
		for l62 in 0..2 {
			self.fRec59[l62 as usize] = 0.0;
		}
		for l63 in 0..2 {
			self.fRec60[l63 as usize] = 0.0;
		}
		self.fTempPerm116 = 0.0;
		self.fTempPerm117 = 0.0;
		self.fTempPerm118 = 0.0;
		for l64 in 0..2 {
			self.fRec64[l64 as usize] = 0.0;
		}
		for l65 in 0..2 {
			self.fRec65[l65 as usize] = 0.0;
		}
		self.fTempPerm119 = 0.0;
		self.fTempPerm120 = 0.0;
		self.fTempPerm121 = 0.0;
		self.fTempPerm122 = 0.0;
		self.fTempPerm123 = 0.0;
		self.fTempPerm124 = 0.0;
		self.fTempPerm125 = 0.0;
		self.fTempPerm126 = 0.0;
		self.fTempPerm127 = 0.0;
		self.fTempPerm128 = 0.0;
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
		self.fTempPerm160 = 0.0;
		self.fTempPerm161 = 0.0;
		self.fTempPerm162 = 0.0;
		self.fTempPerm163 = 0.0;
		self.fTempPerm164 = 0.0;
		self.fTempPerm165 = 0.0;
		self.fTempPerm166 = 0.0;
		self.fTempPerm167 = 0.0;
		self.fTempPerm168 = 0.0;
		for l66 in 0..2 {
			self.fRec61[l66 as usize] = 0.0;
		}
		self.fTempPerm169 = 0.0;
		for l67 in 0..2 {
			self.fRec62[l67 as usize] = 0.0;
		}
		self.fTempPerm170 = 0.0;
		self.fTempPerm171 = 0.0;
		for l68 in 0..2 {
			self.fRec66[l68 as usize] = 0.0;
		}
		for l69 in 0..2 {
			self.fRec67[l69 as usize] = 0.0;
		}
		for l70 in 0..2 {
			self.fRec68[l70 as usize] = 0.0;
		}
		for l71 in 0..2 {
			self.fRec70[l71 as usize] = 0.0;
		}
		for l72 in 0..2 {
			self.fRec71[l72 as usize] = 0.0;
		}
		for l73 in 0..2 {
			self.fRec72[l73 as usize] = 0.0;
		}
		for l74 in 0..2 {
			self.fRec73[l74 as usize] = 0.0;
		}
		for l75 in 0..2 {
			self.fVec3[l75 as usize] = 0.0;
		}
		for l76 in 0..2 {
			self.fRec69[l76 as usize] = 0.0;
		}
		for l77 in 0..2 {
			self.fRec74[l77 as usize] = 0.0;
		}
		for l78 in 0..2 {
			self.fRec75[l78 as usize] = 0.0;
		}
		for l79 in 0..2 {
			self.fRec76[l79 as usize] = 0.0;
		}
		for l80 in 0..2 {
			self.fRec78[l80 as usize] = 0.0;
		}
		for l81 in 0..2 {
			self.fRec79[l81 as usize] = 0.0;
		}
		for l82 in 0..2 {
			self.fRec80[l82 as usize] = 0.0;
		}
		for l83 in 0..2 {
			self.fRec81[l83 as usize] = 0.0;
		}
		for l84 in 0..2 {
			self.fVec4[l84 as usize] = 0.0;
		}
		for l85 in 0..2 {
			self.fRec77[l85 as usize] = 0.0;
		}
		for l86 in 0..2 {
			self.fRec82[l86 as usize] = 0.0;
		}
		for l87 in 0..2 {
			self.fRec83[l87 as usize] = 0.0;
		}
		for l88 in 0..2 {
			self.fRec84[l88 as usize] = 0.0;
		}
		for l89 in 0..2 {
			self.fRec85[l89 as usize] = 0.0;
		}
		for l90 in 0..2 {
			self.fRec86[l90 as usize] = 0.0;
		}
		for l91 in 0..2 {
			self.fRec87[l91 as usize] = 0.0;
		}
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
		for l98 in 0..2 {
			self.fRec94[l98 as usize] = 0.0;
		}
		for l99 in 0..2 {
			self.fRec95[l99 as usize] = 0.0;
		}
		for l100 in 0..2 {
			self.fRec96[l100 as usize] = 0.0;
		}
		for l101 in 0..2 {
			self.fRec97[l101 as usize] = 0.0;
		}
		for l102 in 0..2 {
			self.fRec98[l102 as usize] = 0.0;
		}
		self.fTempPerm172 = 0.0;
		self.fTempPerm173 = 0.0;
		self.fTempPerm174 = 0.0;
		for l103 in 0..2 {
			self.fRec99[l103 as usize] = 0.0;
		}
		self.fTempPerm175 = 0.0;
		for l104 in 0..2 {
			self.fRec100[l104 as usize] = 0.0;
		}
		for l105 in 0..2 {
			self.fRec101[l105 as usize] = 0.0;
		}
		for l106 in 0..2 {
			self.fRec102[l106 as usize] = 0.0;
		}
		for l107 in 0..2 {
			self.fRec103[l107 as usize] = 0.0;
		}
		for l108 in 0..2 {
			self.fRec104[l108 as usize] = 0.0;
		}
		for l109 in 0..2 {
			self.fRec105[l109 as usize] = 0.0;
		}
		for l110 in 0..2 {
			self.fRec106[l110 as usize] = 0.0;
		}
		for l111 in 0..2 {
			self.fRec107[l111 as usize] = 0.0;
		}
		for l112 in 0..2 {
			self.fRec108[l112 as usize] = 0.0;
		}
		for l113 in 0..2 {
			self.fRec109[l113 as usize] = 0.0;
		}
		for l114 in 0..2 {
			self.fRec110[l114 as usize] = 0.0;
		}
		for l115 in 0..2 {
			self.fRec111[l115 as usize] = 0.0;
		}
		for l116 in 0..2 {
			self.fRec112[l116 as usize] = 0.0;
		}
		for l117 in 0..2 {
			self.fRec113[l117 as usize] = 0.0;
		}
		for l118 in 0..2 {
			self.fRec114[l118 as usize] = 0.0;
		}
		for l119 in 0..2 {
			self.fRec115[l119 as usize] = 0.0;
		}
		for l120 in 0..2 {
			self.fRec116[l120 as usize] = 0.0;
		}
		for l121 in 0..2 {
			self.fRec117[l121 as usize] = 0.0;
		}
		for l122 in 0..2 {
			self.fRec118[l122 as usize] = 0.0;
		}
		for l123 in 0..2 {
			self.fRec119[l123 as usize] = 0.0;
		}
		for l124 in 0..2 {
			self.fRec120[l124 as usize] = 0.0;
		}
		for l125 in 0..2 {
			self.fRec121[l125 as usize] = 0.0;
		}
		for l126 in 0..2 {
			self.fRec122[l126 as usize] = 0.0;
		}
		for l127 in 0..2 {
			self.fRec123[l127 as usize] = 0.0;
		}
		for l128 in 0..2 {
			self.fRec124[l128 as usize] = 0.0;
		}
		for l129 in 0..2 {
			self.fRec125[l129 as usize] = 0.0;
		}
		for l130 in 0..2 {
			self.fRec126[l130 as usize] = 0.0;
		}
		for l131 in 0..2 {
			self.fRec127[l131 as usize] = 0.0;
		}
		for l132 in 0..2 {
			self.fRec128[l132 as usize] = 0.0;
		}
		for l133 in 0..2 {
			self.fRec129[l133 as usize] = 0.0;
		}
		for l134 in 0..2 {
			self.fRec130[l134 as usize] = 0.0;
		}
		for l135 in 0..2 {
			self.fRec131[l135 as usize] = 0.0;
		}
		for l136 in 0..2 {
			self.fRec132[l136 as usize] = 0.0;
		}
		for l137 in 0..2 {
			self.fRec133[l137 as usize] = 0.0;
		}
		for l138 in 0..2 {
			self.fRec134[l138 as usize] = 0.0;
		}
		for l139 in 0..2 {
			self.fRec135[l139 as usize] = 0.0;
		}
		for l140 in 0..2 {
			self.fRec136[l140 as usize] = 0.0;
		}
		for l141 in 0..2 {
			self.fRec137[l141 as usize] = 0.0;
		}
		for l142 in 0..2 {
			self.fRec138[l142 as usize] = 0.0;
		}
		for l143 in 0..2 {
			self.fRec139[l143 as usize] = 0.0;
		}
		for l144 in 0..2 {
			self.fRec140[l144 as usize] = 0.0;
		}
		for l145 in 0..2 {
			self.fRec141[l145 as usize] = 0.0;
		}
		for l146 in 0..2 {
			self.fRec142[l146 as usize] = 0.0;
		}
	}
	fn instance_constants(&mut self, sample_rate: i32) {
		self.fSampleRate = sample_rate;
		let mut fConst0: F32 = F32::min(1.92e+05, F32::max(1.0, (self.fSampleRate) as F32));
		self.fConst1 = 1.0 - 44.1 / fConst0;
		self.fConst2 = 1.0 / fConst0;
		self.fConst3 = 6.907755 / fConst0;
		self.fConst4 = 0.00072562357 * fConst0;
		self.fConst5 = 0.8 * fConst0;
		self.fConst6 = 3.0 / fConst0;
		self.fConst7 = 0.45 * fConst0;
		self.fConst8 = 3.1415927 / fConst0;
		self.fConst9 = 4.41e+04 / fConst0;
		self.fConst10 = 628.31854 / fConst0;
		self.fConst11 = 314.15927 / fConst0;
		self.fConst12 = 33.333332 / fConst0;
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
		ui_interface.open_vertical_box("ABDrum");
		ui_interface.declare(None, "0", "");
		ui_interface.open_horizontal_box("Voice");
		ui_interface.declare(Some(ParamIndex(0)), "1", "");
		ui_interface.declare(Some(ParamIndex(0)), "tooltip", "Hit-to-hit variation: pitch, decays, strike position, shape, level");
		ui_interface.add_horizontal_slider("Variation", ParamIndex(0), 0.25, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(1)), "2", "");
		ui_interface.declare(Some(ParamIndex(1)), "tooltip", "An old DSP's clock: the pitch drop and envelopes held in 32- to 1024-sample steps, then a coarser waveform table");
		ui_interface.add_horizontal_slider("Step", ParamIndex(1), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "1", "");
		ui_interface.open_horizontal_box("Tone");
		ui_interface.declare(Some(ParamIndex(2)), "0", "");
		ui_interface.declare(Some(ParamIndex(2)), "scale", "gain");
		ui_interface.add_horizontal_slider("Level", ParamIndex(2), 0.8, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(3)), "10", "");
		ui_interface.declare(Some(ParamIndex(3)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Snap Mod", ParamIndex(3), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(4)), "10", "");
		ui_interface.declare(Some(ParamIndex(4)), "tooltip", "How much quicker the fast decay is: 0 the same, 1 a hundredth");
		ui_interface.add_horizontal_slider("Snap", ParamIndex(4), 0.383, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(5)), "11", "");
		ui_interface.add_horizontal_slider("Tail Level", ParamIndex(5), 0.3, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(6)), "11", "");
		ui_interface.declare(Some(ParamIndex(6)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Tail Level Mod", ParamIndex(6), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(7)), "12", "");
		ui_interface.add_horizontal_slider("Vel Level", ParamIndex(7), 0.6, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(8)), "12", "");
		ui_interface.declare(Some(ParamIndex(8)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Level Mod", ParamIndex(8), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(9)), "13", "");
		ui_interface.add_horizontal_slider("Vel Pitch", ParamIndex(9), 0.4, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(10)), "13", "");
		ui_interface.declare(Some(ParamIndex(10)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Pitch Mod", ParamIndex(10), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(11)), "14", "");
		ui_interface.add_horizontal_slider("Vel Shape", ParamIndex(11), 0.2, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(12)), "14", "");
		ui_interface.declare(Some(ParamIndex(12)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Shape Mod", ParamIndex(12), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(13)), "15", "");
		ui_interface.declare(Some(ParamIndex(13)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Hold Mod", ParamIndex(13), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(14)), "15", "");
		ui_interface.declare(Some(ParamIndex(14)), "tooltip", "The pitch holds at the top this long before it drops");
		ui_interface.declare(Some(ParamIndex(14)), "unit", "ms");
		ui_interface.add_horizontal_slider("Hold", ParamIndex(14), 0.0, 0.0, 5e+01, 0.01);
		ui_interface.declare(Some(ParamIndex(15)), "16", "");
		ui_interface.declare(Some(ParamIndex(15)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Time Mod", ParamIndex(15), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(16)), "16", "");
		ui_interface.declare(Some(ParamIndex(16)), "tooltip", "Softer hits drop quicker: at full, a silent hit drops in a quarter of the time");
		ui_interface.add_horizontal_slider("Vel Time", ParamIndex(16), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(17)), "17", "");
		ui_interface.declare(Some(ParamIndex(17)), "style", "menu{'FM':0;'Tangle':1;'Shame':2;'VOSIM':3;'Surf':4}");
		ui_interface.add_num_entry("Osc 2", ParamIndex(17), 0.0, 0.0, 4.0, 1.0);
		ui_interface.declare(Some(ParamIndex(18)), "18", "");
		ui_interface.declare(Some(ParamIndex(18)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Ratio Mod", ParamIndex(18), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(19)), "18", "");
		ui_interface.declare(Some(ParamIndex(19)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(19)), "tooltip", "Osc 2's frequency, as a multiple of Tone's (it follows the drop)");
		ui_interface.add_horizontal_slider("Ratio", ParamIndex(19), 2.0, 0.25, 16.0, 0.0001);
		ui_interface.declare(Some(ParamIndex(20)), "19", "");
		ui_interface.declare(Some(ParamIndex(20)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Amount Mod", ParamIndex(20), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(21)), "19", "");
		ui_interface.declare(Some(ParamIndex(21)), "tooltip", "FM: how deep Osc 2 modulates Tone; the others: how much of their sound replaces Tone's");
		ui_interface.add_horizontal_slider("Amount", ParamIndex(21), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(22)), "1", "");
		ui_interface.declare(Some(ParamIndex(22)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Pitch Mod", ParamIndex(22), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(23)), "1", "");
		ui_interface.declare(Some(ParamIndex(23)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(23)), "unit", "Hz");
		ui_interface.add_horizontal_slider("Pitch", ParamIndex(23), 5e+01, 2e+01, 2e+03, 0.01);
		ui_interface.declare(Some(ParamIndex(24)), "20", "");
		ui_interface.declare(Some(ParamIndex(24)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Feedback Mod", ParamIndex(24), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(25)), "20", "");
		ui_interface.declare(Some(ParamIndex(25)), "tooltip", "FM only: Tone modulates itself; at the top, metallic noise");
		ui_interface.add_horizontal_slider("Feedback", ParamIndex(25), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(26)), "21", "");
		ui_interface.declare(Some(ParamIndex(26)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Morph Mod", ParamIndex(26), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(27)), "21", "");
		ui_interface.declare(Some(ParamIndex(27)), "tooltip", "Tangle and Shame: walks through their ways of combining Tone and Osc 2");
		ui_interface.add_horizontal_slider("Morph", ParamIndex(27), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(28)), "22", "");
		ui_interface.declare(Some(ParamIndex(28)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Window Mod", ParamIndex(28), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(29)), "22", "");
		ui_interface.declare(Some(ParamIndex(29)), "tooltip", "VOSIM only: how fast each cycle's burst fades (a wider formant as it steepens)");
		ui_interface.add_horizontal_slider("Window", ParamIndex(29), 0.3, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(30)), "23", "");
		ui_interface.declare(Some(ParamIndex(30)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Rattle Mod", ParamIndex(30), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(31)), "23", "");
		ui_interface.declare(Some(ParamIndex(31)), "tooltip", "Tone ring-modulated by pink noise: a noisy halo that rides its pitch");
		ui_interface.add_horizontal_slider("Rattle", ParamIndex(31), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(32)), "24", "");
		ui_interface.declare(Some(ParamIndex(32)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Damp Mod", ParamIndex(32), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(33)), "24", "");
		ui_interface.declare(Some(ParamIndex(33)), "tooltip", "A lowpass gate: open at the peak, closing as the hit fades (harder hits open further)");
		ui_interface.add_horizontal_slider("Damp", ParamIndex(33), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(34)), "2", "");
		ui_interface.add_check_button("Keytrack", ParamIndex(34));
		ui_interface.declare(Some(ParamIndex(35)), "3", "");
		ui_interface.add_horizontal_slider("Shape", ParamIndex(35), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(36)), "3", "");
		ui_interface.declare(Some(ParamIndex(36)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Shape Mod", ParamIndex(36), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(37)), "4", "");
		ui_interface.declare(Some(ParamIndex(37)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Drop Mod", ParamIndex(37), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(38)), "4", "");
		ui_interface.declare(Some(ParamIndex(38)), "unit", "st");
		ui_interface.add_horizontal_slider("Drop", ParamIndex(38), 36.0, 0.0, 1.2e+02, 0.01);
		ui_interface.declare(Some(ParamIndex(39)), "5", "");
		ui_interface.declare(Some(ParamIndex(39)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Split Mod", ParamIndex(39), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(40)), "5", "");
		ui_interface.declare(Some(ParamIndex(40)), "tooltip", "Share of the Drop that is fast (the rest is slow)");
		ui_interface.add_horizontal_slider("Split", ParamIndex(40), 0.333, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(41)), "6", "");
		ui_interface.declare(Some(ParamIndex(41)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Fast Time Mod", ParamIndex(41), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(42)), "6", "");
		ui_interface.declare(Some(ParamIndex(42)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(42)), "unit", "ms");
		ui_interface.add_horizontal_slider("Fast Time", ParamIndex(42), 4.0, 1.0, 2e+01, 0.01);
		ui_interface.declare(Some(ParamIndex(43)), "7", "");
		ui_interface.declare(Some(ParamIndex(43)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Slow Time Mod", ParamIndex(43), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(44)), "7", "");
		ui_interface.declare(Some(ParamIndex(44)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(44)), "unit", "ms");
		ui_interface.add_horizontal_slider("Slow Time", ParamIndex(44), 8e+01, 2e+01, 5e+02, 0.1);
		ui_interface.declare(Some(ParamIndex(45)), "8", "");
		ui_interface.declare(Some(ParamIndex(45)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Attack Mod", ParamIndex(45), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(46)), "8", "");
		ui_interface.declare(Some(ParamIndex(46)), "unit", "ms");
		ui_interface.add_horizontal_slider("Attack", ParamIndex(46), 0.0, 0.0, 1e+01, 0.01);
		ui_interface.declare(Some(ParamIndex(47)), "9", "");
		ui_interface.declare(Some(ParamIndex(47)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Decay Mod", ParamIndex(47), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(48)), "9", "");
		ui_interface.declare(Some(ParamIndex(48)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(48)), "unit", "ms");
		ui_interface.add_horizontal_slider("Decay", ParamIndex(48), 7e+02, 2e+01, 4e+03, 0.1);
		ui_interface.close_box();
		ui_interface.declare(None, "2", "");
		ui_interface.open_horizontal_box("Body");
		ui_interface.declare(Some(ParamIndex(49)), "0", "");
		ui_interface.declare(Some(ParamIndex(49)), "scale", "gain");
		ui_interface.add_horizontal_slider("Level", ParamIndex(49), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(50)), "10", "");
		ui_interface.declare(Some(ParamIndex(50)), "style", "menu{'Modes':0;'String':1}");
		ui_interface.add_num_entry("Model", ParamIndex(50), 0.0, 0.0, 1.0, 1.0);
		ui_interface.declare(Some(ParamIndex(51)), "1", "");
		ui_interface.declare(Some(ParamIndex(51)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Offset Mod", ParamIndex(51), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(52)), "1", "");
		ui_interface.declare(Some(ParamIndex(52)), "unit", "st");
		ui_interface.add_horizontal_slider("Offset", ParamIndex(52), 0.0, -24.0, 24.0, 0.01);
		ui_interface.declare(Some(ParamIndex(53)), "2", "");
		ui_interface.add_horizontal_slider("Material", ParamIndex(53), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(54)), "2", "");
		ui_interface.declare(Some(ParamIndex(54)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Material Mod", ParamIndex(54), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(55)), "3", "");
		ui_interface.declare(Some(ParamIndex(55)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Strike Mod", ParamIndex(55), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(56)), "3", "");
		ui_interface.declare(Some(ParamIndex(56)), "tooltip", "Mallet hardness, and brightness with it");
		ui_interface.add_horizontal_slider("Strike", ParamIndex(56), 0.5, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(57)), "4", "");
		ui_interface.declare(Some(ParamIndex(57)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Decay Mod", ParamIndex(57), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(58)), "4", "");
		ui_interface.declare(Some(ParamIndex(58)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(58)), "unit", "ms");
		ui_interface.add_horizontal_slider("Decay", ParamIndex(58), 4e+02, 2e+01, 4e+03, 0.1);
		ui_interface.declare(Some(ParamIndex(59)), "5", "");
		ui_interface.declare(Some(ParamIndex(59)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Damping Mod", ParamIndex(59), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(60)), "5", "");
		ui_interface.declare(Some(ParamIndex(60)), "tooltip", "Above the middle the upper modes die sooner and start quieter; below, they ring brighter");
		ui_interface.add_horizontal_slider("Damping", ParamIndex(60), 0.5, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(61)), "6", "");
		ui_interface.add_horizontal_slider("Vel Brightness", ParamIndex(61), 0.4, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(62)), "6", "");
		ui_interface.declare(Some(ParamIndex(62)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Brightness Mod", ParamIndex(62), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(63)), "7", "");
		ui_interface.add_horizontal_slider("Vel Bend", ParamIndex(63), 0.3, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(64)), "7", "");
		ui_interface.declare(Some(ParamIndex(64)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Bend Mod", ParamIndex(64), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(65)), "8", "");
		ui_interface.add_horizontal_slider("Vel Decay", ParamIndex(65), 0.2, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(66)), "8", "");
		ui_interface.declare(Some(ParamIndex(66)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Decay Mod", ParamIndex(66), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(67)), "9", "");
		ui_interface.declare(Some(ParamIndex(67)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Clip Mod", ParamIndex(67), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(68)), "9", "");
		ui_interface.declare(Some(ParamIndex(68)), "tooltip", "Clips each mode's ring inside the resonator, harder the harder the hit: loud starts squash and ring lopsided");
		ui_interface.add_horizontal_slider("Clip", ParamIndex(68), 0.0, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "3", "");
		ui_interface.open_horizontal_box("Noise");
		ui_interface.declare(Some(ParamIndex(69)), "0", "");
		ui_interface.declare(Some(ParamIndex(69)), "scale", "gain");
		ui_interface.add_horizontal_slider("Level", ParamIndex(69), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(70)), "10", "");
		ui_interface.declare(Some(ParamIndex(70)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Snap Mod", ParamIndex(70), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(71)), "10", "");
		ui_interface.declare(Some(ParamIndex(71)), "tooltip", "How much quicker the fast decay is: 0 the same, 1 a hundredth");
		ui_interface.add_horizontal_slider("Snap", ParamIndex(71), 0.31, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(72)), "11", "");
		ui_interface.add_horizontal_slider("Tail Level", ParamIndex(72), 0.2, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(73)), "11", "");
		ui_interface.declare(Some(ParamIndex(73)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Tail Level Mod", ParamIndex(73), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(74)), "12", "");
		ui_interface.add_horizontal_slider("Clap", ParamIndex(74), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(75)), "12", "");
		ui_interface.declare(Some(ParamIndex(75)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Clap Mod", ParamIndex(75), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(76)), "13", "");
		ui_interface.add_horizontal_slider("Density", ParamIndex(76), 1.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(77)), "13", "");
		ui_interface.declare(Some(ParamIndex(77)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Density Mod", ParamIndex(77), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(78)), "14", "");
		ui_interface.add_horizontal_slider("Crush", ParamIndex(78), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(79)), "14", "");
		ui_interface.declare(Some(ParamIndex(79)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Crush Mod", ParamIndex(79), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(80)), "15", "");
		ui_interface.add_horizontal_slider("Vel Level", ParamIndex(80), 0.6, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(81)), "15", "");
		ui_interface.declare(Some(ParamIndex(81)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Level Mod", ParamIndex(81), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(82)), "16", "");
		ui_interface.declare(Some(ParamIndex(82)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Loop Pitch Mod", ParamIndex(82), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(83)), "16", "");
		ui_interface.declare(Some(ParamIndex(83)), "tooltip", "Playback pitch of the loop only");
		ui_interface.declare(Some(ParamIndex(83)), "unit", "st");
		ui_interface.add_horizontal_slider("Loop Pitch", ParamIndex(83), 0.0, -24.0, 24.0, 0.01);
		ui_interface.declare(Some(ParamIndex(84)), "17", "");
		ui_interface.declare(Some(ParamIndex(84)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Bite Mod", ParamIndex(84), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(85)), "17", "");
		ui_interface.declare(Some(ParamIndex(85)), "tooltip", "The envelope drives the noise into a transistor curve: gritty at the hit, clean as it decays");
		ui_interface.add_horizontal_slider("Bite", ParamIndex(85), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(86)), "18", "");
		ui_interface.declare(Some(ParamIndex(86)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Spread Mod", ParamIndex(86), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(87)), "18", "");
		ui_interface.declare(Some(ParamIndex(87)), "tooltip", "Metal only: 0 is the 808's ratios; down slides them onto the harmonic series, up stretches them");
		ui_interface.add_horizontal_slider("Spread", ParamIndex(87), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(88)), "19", "");
		ui_interface.declare(Some(ParamIndex(88)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Size Mod", ParamIndex(88), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(89)), "19", "");
		ui_interface.declare(Some(ParamIndex(89)), "tooltip", "Impulse: each lobe's length, 1 to 48 samples. Grains: how long each grain rings, 0.3 to 30 ms");
		ui_interface.add_horizontal_slider("Size", ParamIndex(89), 0.5, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(90)), "1", "");
		ui_interface.declare(Some(ParamIndex(90)), "style", "menu{'White':0;'Pink':1;'Dust':2;'Sample & Hold':3;'Metal':4;'RF':5;'Ramp':6;'Impulse':7;'Grains':8}");
		ui_interface.add_num_entry("Generator", ParamIndex(90), 0.0, 0.0, 8.0, 1.0);
		ui_interface.declare(Some(ParamIndex(91)), "20", "");
		ui_interface.declare(Some(ParamIndex(91)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Lean Mod", ParamIndex(91), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(92)), "20", "");
		ui_interface.declare(Some(ParamIndex(92)), "tooltip", "Impulse only: the negative lobe after the positive one (0 none; 1 as tall: no DC, thinner)");
		ui_interface.add_horizontal_slider("Lean", ParamIndex(92), 0.5, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(93)), "2", "");
		ui_interface.declare(Some(ParamIndex(93)), "style", "menu{'Steady: 018 SH101 Noise':0;'Steady: 023 RF Nomad Tuning Noise':1;'Steady: 028 4ms SMR Resonator Constant':2;'Steady: 145 DSE Static Constant':3;'Steady: 148 DSE Static Constant':4;'Steady: 149 DSE Static Constant':5;'Steady: 156 DSE Off Station':6;'Steady: 192 Sony Static Constant':7;'Steady: 197 Sony Static Constant with Warble Tone':8;'Steady: 214 Yaesu Transceiver Static Constant':9;'Steady: 232B Yaesu Transceiver Static Constant with Tone':10;'Steady: Beehive Contact':11;'Steady: CD Glitch-bounce-6':12;'Steady: CD Glitch-bounce-7':13;'Steady: Noise-bounce-3':14;'Steady: Noise':15;'Steady: Quiet Street':16;'Crackle: 161 DSE Static with Tone':17;'Crackle: Honey Badger-bounce-2':18;'Crackle: StaticNoise_FX_SP02':19;'Crackle: StaticNoise_FX_SP03':20;'Crackle: StaticNoise_FX_SP04':21;'Crackle: StaticNoise_FX_SP05':22;'Crackle: StaticNoise_FX_SP16':23;'Crackle: StaticNoise_FX_SP17':24;'Crackle: StaticNoise_FX_SP22':25;'Crackle: StaticNoise_FX_SP23':26;'Modulated: Blue Jays Woodpecker-bounce-1':27;'Modulated: CD_Glitch_02_SP':28;'Modulated: CD_Glitch_13_SP':29;'Modulated: CD_Glitch_32_SP':30;'Modulated: CD_Glitch_39_SP':31;'Modulated: Circuit Bent-bounce-1':32;'Modulated: Jungle-bounce-1':33;'Modulated: StaticNoise_FX_SP13':34;'Modulated: StaticNoise_FX_SP18':35;'Modulated: StaticNoise_FX_SP21':36;'Modulated: StaticNoise_FX_SP25':37;'Modulated: StaticNoise_FX_SP26':38;'Modulated: StaticNoise_FX_SP27':39;'Modulated: StaticNoise_FX_SP28':40;'Modulated: StaticNoise_FX_SP29':41;'Modulated: StaticNoise_FX_SP31':42;'Modulated: StaticNoise_FX_SP33':43;'Modulated: iPad':44}");
		ui_interface.add_num_entry("Loop", ParamIndex(93), 0.0, 0.0, 44.0, 1.0);
		ui_interface.declare(Some(ParamIndex(94)), "3", "");
		ui_interface.declare(Some(ParamIndex(94)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Blend Mod", ParamIndex(94), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(95)), "3", "");
		ui_interface.declare(Some(ParamIndex(95)), "tooltip", "0 = generator, 1 = loop");
		ui_interface.add_horizontal_slider("Blend", ParamIndex(95), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(96)), "4", "");
		ui_interface.declare(Some(ParamIndex(96)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Bandpass Mod", ParamIndex(96), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(97)), "4", "");
		ui_interface.declare(Some(ParamIndex(97)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(97)), "unit", "Hz");
		ui_interface.add_horizontal_slider("Bandpass", ParamIndex(97), 2.5e+03, 1e+02, 1.2e+04, 0.1);
		ui_interface.declare(Some(ParamIndex(98)), "5", "");
		ui_interface.declare(Some(ParamIndex(98)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Q Mod", ParamIndex(98), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(99)), "5", "");
		ui_interface.declare(Some(ParamIndex(99)), "tooltip", "0 = flat (only the highpass acts); 1 = 24 dB/oct skirts");
		ui_interface.add_horizontal_slider("Q", ParamIndex(99), 0.3, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(100)), "6", "");
		ui_interface.declare(Some(ParamIndex(100)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Highpass Mod", ParamIndex(100), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(101)), "6", "");
		ui_interface.declare(Some(ParamIndex(101)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(101)), "unit", "Hz");
		ui_interface.add_horizontal_slider("Highpass", ParamIndex(101), 3e+02, 2e+01, 8e+03, 0.1);
		ui_interface.declare(Some(ParamIndex(102)), "7", "");
		ui_interface.add_horizontal_slider("Env Amount", ParamIndex(102), 0.2, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(103)), "7", "");
		ui_interface.declare(Some(ParamIndex(103)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Env Amount Mod", ParamIndex(103), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(104)), "8", "");
		ui_interface.declare(Some(ParamIndex(104)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Attack Mod", ParamIndex(104), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(105)), "8", "");
		ui_interface.declare(Some(ParamIndex(105)), "unit", "ms");
		ui_interface.add_horizontal_slider("Attack", ParamIndex(105), 0.0, 0.0, 1e+01, 0.01);
		ui_interface.declare(Some(ParamIndex(106)), "9", "");
		ui_interface.declare(Some(ParamIndex(106)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Decay Mod", ParamIndex(106), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(107)), "9", "");
		ui_interface.declare(Some(ParamIndex(107)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(107)), "unit", "ms");
		ui_interface.add_horizontal_slider("Decay", ParamIndex(107), 2.5e+02, 2e+01, 4e+03, 0.1);
		ui_interface.close_box();
		ui_interface.declare(None, "4", "");
		ui_interface.open_horizontal_box("Sample 1");
		ui_interface.declare(Some(ParamIndex(108)), "0", "");
		ui_interface.declare(Some(ParamIndex(108)), "scale", "gain");
		ui_interface.add_horizontal_slider("Level", ParamIndex(108), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(109)), "1", "");
		ui_interface.declare(Some(ParamIndex(109)), "style", "menu{'Thump':0;'Knock':1;'Spark':2}");
		ui_interface.add_num_entry("Set", ParamIndex(109), 0.0, 0.0, 2.0, 1.0);
		ui_interface.declare(Some(ParamIndex(110)), "2", "");
		ui_interface.add_num_entry("Sample", ParamIndex(110), 1.0, 1.0, 58.0, 1.0);
		ui_interface.declare(Some(ParamIndex(111)), "3", "");
		ui_interface.declare(Some(ParamIndex(111)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Pitch Mod", ParamIndex(111), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(112)), "3", "");
		ui_interface.declare(Some(ParamIndex(112)), "unit", "st");
		ui_interface.add_horizontal_slider("Pitch", ParamIndex(112), 0.0, -24.0, 24.0, 0.01);
		ui_interface.declare(Some(ParamIndex(113)), "4", "");
		ui_interface.declare(Some(ParamIndex(113)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Decay Mod", ParamIndex(113), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(114)), "4", "");
		ui_interface.declare(Some(ParamIndex(114)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(114)), "tooltip", "Fades the hit out; the top of the range plays it whole");
		ui_interface.declare(Some(ParamIndex(114)), "unit", "ms");
		ui_interface.add_horizontal_slider("Decay", ParamIndex(114), 2e+03, 5.0, 2e+03, 0.1);
		ui_interface.declare(Some(ParamIndex(115)), "5", "");
		ui_interface.declare(Some(ParamIndex(115)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Body Send Mod", ParamIndex(115), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(116)), "5", "");
		ui_interface.declare(Some(ParamIndex(116)), "tooltip", "How hard this hit strikes the Body. As the sends rise, the Body's own mallet fades out");
		ui_interface.add_horizontal_slider("Body Send", ParamIndex(116), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(117)), "6", "");
		ui_interface.add_horizontal_slider("Vel Level", ParamIndex(117), 0.6, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(118)), "6", "");
		ui_interface.declare(Some(ParamIndex(118)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Level Mod", ParamIndex(118), 0.0, -1.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "5", "");
		ui_interface.open_horizontal_box("Sample 2");
		ui_interface.declare(Some(ParamIndex(119)), "0", "");
		ui_interface.declare(Some(ParamIndex(119)), "scale", "gain");
		ui_interface.add_horizontal_slider("Level", ParamIndex(119), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(120)), "1", "");
		ui_interface.declare(Some(ParamIndex(120)), "style", "menu{'Thump':0;'Knock':1;'Spark':2}");
		ui_interface.add_num_entry("Set", ParamIndex(120), 2.0, 0.0, 2.0, 1.0);
		ui_interface.declare(Some(ParamIndex(121)), "2", "");
		ui_interface.add_num_entry("Sample", ParamIndex(121), 1.0, 1.0, 58.0, 1.0);
		ui_interface.declare(Some(ParamIndex(122)), "3", "");
		ui_interface.declare(Some(ParamIndex(122)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Pitch Mod", ParamIndex(122), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(123)), "3", "");
		ui_interface.declare(Some(ParamIndex(123)), "unit", "st");
		ui_interface.add_horizontal_slider("Pitch", ParamIndex(123), 0.0, -24.0, 24.0, 0.01);
		ui_interface.declare(Some(ParamIndex(124)), "4", "");
		ui_interface.declare(Some(ParamIndex(124)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Decay Mod", ParamIndex(124), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(125)), "4", "");
		ui_interface.declare(Some(ParamIndex(125)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(125)), "tooltip", "Fades the hit out; the top of the range plays it whole");
		ui_interface.declare(Some(ParamIndex(125)), "unit", "ms");
		ui_interface.add_horizontal_slider("Decay", ParamIndex(125), 2e+03, 5.0, 2e+03, 0.1);
		ui_interface.declare(Some(ParamIndex(126)), "5", "");
		ui_interface.declare(Some(ParamIndex(126)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Body Send Mod", ParamIndex(126), 0.0, -1.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(127)), "5", "");
		ui_interface.declare(Some(ParamIndex(127)), "tooltip", "How hard this hit strikes the Body. As the sends rise, the Body's own mallet fades out");
		ui_interface.add_horizontal_slider("Body Send", ParamIndex(127), 0.0, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(128)), "6", "");
		ui_interface.add_horizontal_slider("Vel Level", ParamIndex(128), 0.6, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(129)), "6", "");
		ui_interface.declare(Some(ParamIndex(129)), "tooltip", "Envelope send, -1..1 of the knob's travel");
		ui_interface.add_horizontal_slider("Vel Level Mod", ParamIndex(129), 0.0, -1.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.declare(None, "6", "");
		ui_interface.open_horizontal_box("Envelope");
		ui_interface.declare(Some(ParamIndex(130)), "0", "");
		ui_interface.declare(Some(ParamIndex(130)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(130)), "unit", "ms");
		ui_interface.add_horizontal_slider("Attack", ParamIndex(130), 0.0, 0.0, 1e+03, 0.1);
		ui_interface.declare(Some(ParamIndex(131)), "1", "");
		ui_interface.declare(Some(ParamIndex(131)), "scale", "log");
		ui_interface.declare(Some(ParamIndex(131)), "unit", "ms");
		ui_interface.add_horizontal_slider("Decay", ParamIndex(131), 3e+02, 5.0, 4e+03, 0.1);
		ui_interface.declare(Some(ParamIndex(132)), "2", "");
		ui_interface.declare(Some(ParamIndex(132)), "tooltip", "0: a straight fall; 1: snaps down, then tails off");
		ui_interface.add_horizontal_slider("Curve", ParamIndex(132), 0.5, 0.0, 1.0, 0.001);
		ui_interface.declare(Some(ParamIndex(133)), "3", "");
		ui_interface.declare(Some(ParamIndex(133)), "tooltip", "How much the hit's velocity scales the envelope");
		ui_interface.add_horizontal_slider("Velocity", ParamIndex(133), 0.5, 0.0, 1.0, 0.001);
		ui_interface.close_box();
		ui_interface.add_horizontal_slider("freq", ParamIndex(134), 261.6256, 2e+01, 8e+03, 0.01);
		ui_interface.add_horizontal_slider("gain", ParamIndex(135), 0.8, 0.0, 1.0, 0.01);
		ui_interface.add_button("gate", ParamIndex(136));
		ui_interface.add_horizontal_slider("seed", ParamIndex(137), 0.0, 0.0, 1.0, 1e-06);
		ui_interface.close_box();
	}
	
	fn get_param(&self, param: ParamIndex) -> Option<Self::T> {
		match param.0 {
			136 => Some(self.fButton0),
			34 => Some(self.fCheckbox0),
			17 => Some(self.fEntry0),
			109 => Some(self.fEntry1),
			110 => Some(self.fEntry2),
			120 => Some(self.fEntry3),
			121 => Some(self.fEntry4),
			90 => Some(self.fEntry5),
			93 => Some(self.fEntry6),
			50 => Some(self.fEntry7),
			3 => Some(self.fHslider0),
			4 => Some(self.fHslider1),
			48 => Some(self.fHslider10),
			59 => Some(self.fHslider100),
			60 => Some(self.fHslider101),
			103 => Some(self.fHslider102),
			102 => Some(self.fHslider103),
			96 => Some(self.fHslider104),
			97 => Some(self.fHslider105),
			82 => Some(self.fHslider106),
			83 => Some(self.fHslider107),
			94 => Some(self.fHslider108),
			95 => Some(self.fHslider109),
			6 => Some(self.fHslider11),
			79 => Some(self.fHslider110),
			78 => Some(self.fHslider111),
			77 => Some(self.fHslider112),
			76 => Some(self.fHslider113),
			98 => Some(self.fHslider114),
			99 => Some(self.fHslider115),
			100 => Some(self.fHslider116),
			101 => Some(self.fHslider117),
			67 => Some(self.fHslider118),
			68 => Some(self.fHslider119),
			5 => Some(self.fHslider12),
			84 => Some(self.fHslider120),
			85 => Some(self.fHslider121),
			86 => Some(self.fHslider122),
			87 => Some(self.fHslider123),
			88 => Some(self.fHslider124),
			89 => Some(self.fHslider125),
			91 => Some(self.fHslider126),
			92 => Some(self.fHslider127),
			45 => Some(self.fHslider13),
			46 => Some(self.fHslider14),
			1 => Some(self.fHslider15),
			32 => Some(self.fHslider16),
			33 => Some(self.fHslider17),
			30 => Some(self.fHslider18),
			31 => Some(self.fHslider19),
			131 => Some(self.fHslider2),
			24 => Some(self.fHslider20),
			25 => Some(self.fHslider21),
			20 => Some(self.fHslider22),
			21 => Some(self.fHslider23),
			8 => Some(self.fHslider24),
			7 => Some(self.fHslider25),
			12 => Some(self.fHslider26),
			11 => Some(self.fHslider27),
			36 => Some(self.fHslider28),
			35 => Some(self.fHslider29),
			130 => Some(self.fHslider3),
			15 => Some(self.fHslider30),
			16 => Some(self.fHslider31),
			13 => Some(self.fHslider32),
			14 => Some(self.fHslider33),
			10 => Some(self.fHslider34),
			9 => Some(self.fHslider35),
			43 => Some(self.fHslider36),
			44 => Some(self.fHslider37),
			39 => Some(self.fHslider38),
			40 => Some(self.fHslider39),
			132 => Some(self.fHslider4),
			41 => Some(self.fHslider40),
			42 => Some(self.fHslider41),
			37 => Some(self.fHslider42),
			38 => Some(self.fHslider43),
			22 => Some(self.fHslider44),
			23 => Some(self.fHslider45),
			134 => Some(self.fHslider46),
			2 => Some(self.fHslider47),
			28 => Some(self.fHslider48),
			29 => Some(self.fHslider49),
			135 => Some(self.fHslider5),
			18 => Some(self.fHslider50),
			19 => Some(self.fHslider51),
			26 => Some(self.fHslider52),
			27 => Some(self.fHslider53),
			118 => Some(self.fHslider54),
			117 => Some(self.fHslider55),
			108 => Some(self.fHslider56),
			113 => Some(self.fHslider57),
			114 => Some(self.fHslider58),
			111 => Some(self.fHslider59),
			133 => Some(self.fHslider6),
			112 => Some(self.fHslider60),
			129 => Some(self.fHslider61),
			128 => Some(self.fHslider62),
			119 => Some(self.fHslider63),
			124 => Some(self.fHslider64),
			125 => Some(self.fHslider65),
			122 => Some(self.fHslider66),
			123 => Some(self.fHslider67),
			126 => Some(self.fHslider68),
			127 => Some(self.fHslider69),
			0 => Some(self.fHslider7),
			115 => Some(self.fHslider70),
			116 => Some(self.fHslider71),
			55 => Some(self.fHslider72),
			56 => Some(self.fHslider73),
			49 => Some(self.fHslider74),
			75 => Some(self.fHslider75),
			74 => Some(self.fHslider76),
			106 => Some(self.fHslider77),
			107 => Some(self.fHslider78),
			73 => Some(self.fHslider79),
			137 => Some(self.fHslider8),
			72 => Some(self.fHslider80),
			70 => Some(self.fHslider81),
			71 => Some(self.fHslider82),
			104 => Some(self.fHslider83),
			105 => Some(self.fHslider84),
			81 => Some(self.fHslider85),
			80 => Some(self.fHslider86),
			69 => Some(self.fHslider87),
			54 => Some(self.fHslider88),
			53 => Some(self.fHslider89),
			47 => Some(self.fHslider9),
			64 => Some(self.fHslider90),
			63 => Some(self.fHslider91),
			51 => Some(self.fHslider92),
			52 => Some(self.fHslider93),
			66 => Some(self.fHslider94),
			65 => Some(self.fHslider95),
			57 => Some(self.fHslider96),
			58 => Some(self.fHslider97),
			62 => Some(self.fHslider98),
			61 => Some(self.fHslider99),
			_ => None,
		}
	}
	
	fn set_param(&mut self, param: ParamIndex, value: Self::T) {
		match param.0 {
			136 => { self.fButton0 = value }
			34 => { self.fCheckbox0 = value }
			17 => { self.fEntry0 = value }
			109 => { self.fEntry1 = value }
			110 => { self.fEntry2 = value }
			120 => { self.fEntry3 = value }
			121 => { self.fEntry4 = value }
			90 => { self.fEntry5 = value }
			93 => { self.fEntry6 = value }
			50 => { self.fEntry7 = value }
			3 => { self.fHslider0 = value }
			4 => { self.fHslider1 = value }
			48 => { self.fHslider10 = value }
			59 => { self.fHslider100 = value }
			60 => { self.fHslider101 = value }
			103 => { self.fHslider102 = value }
			102 => { self.fHslider103 = value }
			96 => { self.fHslider104 = value }
			97 => { self.fHslider105 = value }
			82 => { self.fHslider106 = value }
			83 => { self.fHslider107 = value }
			94 => { self.fHslider108 = value }
			95 => { self.fHslider109 = value }
			6 => { self.fHslider11 = value }
			79 => { self.fHslider110 = value }
			78 => { self.fHslider111 = value }
			77 => { self.fHslider112 = value }
			76 => { self.fHslider113 = value }
			98 => { self.fHslider114 = value }
			99 => { self.fHslider115 = value }
			100 => { self.fHslider116 = value }
			101 => { self.fHslider117 = value }
			67 => { self.fHslider118 = value }
			68 => { self.fHslider119 = value }
			5 => { self.fHslider12 = value }
			84 => { self.fHslider120 = value }
			85 => { self.fHslider121 = value }
			86 => { self.fHslider122 = value }
			87 => { self.fHslider123 = value }
			88 => { self.fHslider124 = value }
			89 => { self.fHslider125 = value }
			91 => { self.fHslider126 = value }
			92 => { self.fHslider127 = value }
			45 => { self.fHslider13 = value }
			46 => { self.fHslider14 = value }
			1 => { self.fHslider15 = value }
			32 => { self.fHslider16 = value }
			33 => { self.fHslider17 = value }
			30 => { self.fHslider18 = value }
			31 => { self.fHslider19 = value }
			131 => { self.fHslider2 = value }
			24 => { self.fHslider20 = value }
			25 => { self.fHslider21 = value }
			20 => { self.fHslider22 = value }
			21 => { self.fHslider23 = value }
			8 => { self.fHslider24 = value }
			7 => { self.fHslider25 = value }
			12 => { self.fHslider26 = value }
			11 => { self.fHslider27 = value }
			36 => { self.fHslider28 = value }
			35 => { self.fHslider29 = value }
			130 => { self.fHslider3 = value }
			15 => { self.fHslider30 = value }
			16 => { self.fHslider31 = value }
			13 => { self.fHslider32 = value }
			14 => { self.fHslider33 = value }
			10 => { self.fHslider34 = value }
			9 => { self.fHslider35 = value }
			43 => { self.fHslider36 = value }
			44 => { self.fHslider37 = value }
			39 => { self.fHslider38 = value }
			40 => { self.fHslider39 = value }
			132 => { self.fHslider4 = value }
			41 => { self.fHslider40 = value }
			42 => { self.fHslider41 = value }
			37 => { self.fHslider42 = value }
			38 => { self.fHslider43 = value }
			22 => { self.fHslider44 = value }
			23 => { self.fHslider45 = value }
			134 => { self.fHslider46 = value }
			2 => { self.fHslider47 = value }
			28 => { self.fHslider48 = value }
			29 => { self.fHslider49 = value }
			135 => { self.fHslider5 = value }
			18 => { self.fHslider50 = value }
			19 => { self.fHslider51 = value }
			26 => { self.fHslider52 = value }
			27 => { self.fHslider53 = value }
			118 => { self.fHslider54 = value }
			117 => { self.fHslider55 = value }
			108 => { self.fHslider56 = value }
			113 => { self.fHslider57 = value }
			114 => { self.fHslider58 = value }
			111 => { self.fHslider59 = value }
			133 => { self.fHslider6 = value }
			112 => { self.fHslider60 = value }
			129 => { self.fHslider61 = value }
			128 => { self.fHslider62 = value }
			119 => { self.fHslider63 = value }
			124 => { self.fHslider64 = value }
			125 => { self.fHslider65 = value }
			122 => { self.fHslider66 = value }
			123 => { self.fHslider67 = value }
			126 => { self.fHslider68 = value }
			127 => { self.fHslider69 = value }
			0 => { self.fHslider7 = value }
			115 => { self.fHslider70 = value }
			116 => { self.fHslider71 = value }
			55 => { self.fHslider72 = value }
			56 => { self.fHslider73 = value }
			49 => { self.fHslider74 = value }
			75 => { self.fHslider75 = value }
			74 => { self.fHslider76 = value }
			106 => { self.fHslider77 = value }
			107 => { self.fHslider78 = value }
			73 => { self.fHslider79 = value }
			137 => { self.fHslider8 = value }
			72 => { self.fHslider80 = value }
			70 => { self.fHslider81 = value }
			71 => { self.fHslider82 = value }
			104 => { self.fHslider83 = value }
			105 => { self.fHslider84 = value }
			81 => { self.fHslider85 = value }
			80 => { self.fHslider86 = value }
			69 => { self.fHslider87 = value }
			54 => { self.fHslider88 = value }
			53 => { self.fHslider89 = value }
			47 => { self.fHslider9 = value }
			64 => { self.fHslider90 = value }
			63 => { self.fHslider91 = value }
			51 => { self.fHslider92 = value }
			52 => { self.fHslider93 = value }
			66 => { self.fHslider94 = value }
			65 => { self.fHslider95 = value }
			57 => { self.fHslider96 = value }
			58 => { self.fHslider97 = value }
			62 => { self.fHslider98 = value }
			61 => { self.fHslider99 = value }
			_ => {}
		}
	}
	
	fn compute(&mut self, count: i32, inputs: &[&[Self::T]], outputs: &mut[&mut[Self::T]]) {
		let (outputs0, outputs1, outputs2, outputs3, outputs4, outputs5, outputs6, outputs7, outputs8, outputs9, outputs10, outputs11, outputs12, outputs13, outputs14, outputs15, outputs16, outputs17, outputs18, outputs19, outputs20, outputs21, outputs22, outputs23, outputs24, outputs25, outputs26, outputs27, outputs28, outputs29, outputs30) = if let [outputs0, outputs1, outputs2, outputs3, outputs4, outputs5, outputs6, outputs7, outputs8, outputs9, outputs10, outputs11, outputs12, outputs13, outputs14, outputs15, outputs16, outputs17, outputs18, outputs19, outputs20, outputs21, outputs22, outputs23, outputs24, outputs25, outputs26, outputs27, outputs28, outputs29, outputs30, ..] = outputs {
			let outputs0 = outputs0[..count as usize].iter_mut();
			let outputs1 = outputs1[..count as usize].iter_mut();
			let outputs2 = outputs2[..count as usize].iter_mut();
			let outputs3 = outputs3[..count as usize].iter_mut();
			let outputs4 = outputs4[..count as usize].iter_mut();
			let outputs5 = outputs5[..count as usize].iter_mut();
			let outputs6 = outputs6[..count as usize].iter_mut();
			let outputs7 = outputs7[..count as usize].iter_mut();
			let outputs8 = outputs8[..count as usize].iter_mut();
			let outputs9 = outputs9[..count as usize].iter_mut();
			let outputs10 = outputs10[..count as usize].iter_mut();
			let outputs11 = outputs11[..count as usize].iter_mut();
			let outputs12 = outputs12[..count as usize].iter_mut();
			let outputs13 = outputs13[..count as usize].iter_mut();
			let outputs14 = outputs14[..count as usize].iter_mut();
			let outputs15 = outputs15[..count as usize].iter_mut();
			let outputs16 = outputs16[..count as usize].iter_mut();
			let outputs17 = outputs17[..count as usize].iter_mut();
			let outputs18 = outputs18[..count as usize].iter_mut();
			let outputs19 = outputs19[..count as usize].iter_mut();
			let outputs20 = outputs20[..count as usize].iter_mut();
			let outputs21 = outputs21[..count as usize].iter_mut();
			let outputs22 = outputs22[..count as usize].iter_mut();
			let outputs23 = outputs23[..count as usize].iter_mut();
			let outputs24 = outputs24[..count as usize].iter_mut();
			let outputs25 = outputs25[..count as usize].iter_mut();
			let outputs26 = outputs26[..count as usize].iter_mut();
			let outputs27 = outputs27[..count as usize].iter_mut();
			let outputs28 = outputs28[..count as usize].iter_mut();
			let outputs29 = outputs29[..count as usize].iter_mut();
			let outputs30 = outputs30[..count as usize].iter_mut();
			(outputs0, outputs1, outputs2, outputs3, outputs4, outputs5, outputs6, outputs7, outputs8, outputs9, outputs10, outputs11, outputs12, outputs13, outputs14, outputs15, outputs16, outputs17, outputs18, outputs19, outputs20, outputs21, outputs22, outputs23, outputs24, outputs25, outputs26, outputs27, outputs28, outputs29, outputs30)
		} else {
			panic!("wrong number of outputs");
		};
		let mut fSlow0: F32 = self.fButton0;
		let mut fSlow1: F32 = self.fHslider0;
		let mut fSlow2: F32 = self.fHslider1;
		let mut fSlow3: F32 = self.fHslider2;
		let mut fSlow4: F32 = self.fHslider3;
		let mut fSlow5: F32 = self.fHslider4;
		let mut fSlow6: F32 = self.fHslider5;
		let mut fSlow7: F32 = self.fHslider6;
		let mut fSlow8: F32 = self.fHslider7;
		let mut fSlow9: F32 = self.fHslider8;
		let mut fSlow10: F32 = 12.9898 * fSlow9;
		let mut fSlow11: F32 = 43758.547 * F32::sin(fSlow10 + 312.932);
		let mut fSlow12: F32 = 0.1 * (2.0 * (fSlow11 - F32::floor(fSlow11)) + -1.0);
		let mut fSlow13: F32 = self.fHslider9;
		let mut fSlow14: F32 = self.fHslider10;
		let mut fSlow15: F32 = self.fHslider11;
		let mut fSlow16: F32 = self.fHslider12;
		let mut fSlow17: F32 = 43758.547 * F32::sin(fSlow10 + 391.165);
		let mut fSlow18: F32 = 0.1 * (2.0 * (fSlow17 - F32::floor(fSlow17)) + -1.0);
		let mut fSlow19: F32 = self.fHslider13;
		let mut fSlow20: F32 = self.fHslider14;
		let mut fSlow21: F32 = self.fHslider15;
		let mut fSlow22: F32 = ((fSlow21 > 0.0001) as i32) as u32 as F32;
		let mut iSlow23: i32 = (fSlow22 != 0.0) as i32;
		let mut fSlow24: F32 = F32::max(1.0, F32::floor(self.fConst4 * F32::exp(3.465736 * F32::min(1.0, 1.6666666 * fSlow21)) + 0.5));
		let mut iTemp22: i32 = self.iTempPerm0;
		let mut fTemp23: F32 = self.fTempPerm1;
		let mut fSlow25: F32 = self.fHslider16;
		let mut fSlow26: F32 = self.fHslider17;
		let mut iSlow27: i32 = ((F32::abs(fSlow26) > 0.0001) as i32) | ((F32::abs(fSlow25) > 0.0001) as i32);
		let mut fSlow28: F32 = (iSlow27) as F32;
		let mut iSlow29: i32 = (fSlow28 != 0.0) as i32;
		let mut fSlow30: F32 = self.fHslider18;
		let mut fSlow31: F32 = self.fHslider19;
		let mut fSlow32: F32 = self.fHslider20;
		let mut fSlow33: F32 = self.fHslider21;
		let mut fSlow34: F32 = self.fEntry0;
		let mut iSlow35: i32 = (fSlow34 == 0.0) as i32;
		let mut fSlow36: F32 = self.fHslider22;
		let mut fSlow37: F32 = self.fHslider23;
		let mut iSlow38: i32 = (((F32::abs(fSlow37) > 0.0001) as i32) | ((F32::abs(fSlow36) > 0.0001) as i32)) | (iSlow35 & (((F32::abs(fSlow33) > 0.0001) as i32) | ((F32::abs(fSlow32) > 0.0001) as i32)));
		let mut fSlow39: F32 = ((iSlow38 | (((F32::abs(fSlow31) > 0.0001) as i32) | ((F32::abs(fSlow30) > 0.0001) as i32))) | iSlow27) as F32;
		let mut iSlow40: i32 = (fSlow39 != 0.0) as i32;
		let mut fTemp24: F32 = self.fTempPerm2;
		let mut fTemp25: F32 = self.fTempPerm3;
		let mut fSlow41: F32 = 43758.547 * F32::sin(fSlow10 + 78.233);
		let mut fSlow42: F32 = 0.075 * (2.0 * (fSlow41 - F32::floor(fSlow41)) + -1.0);
		let mut fSlow43: F32 = self.fHslider24;
		let mut fSlow44: F32 = self.fHslider25;
		let mut fSlow45: F32 = 43758.547 * F32::sin(fSlow10 + 234.699);
		let mut fSlow46: F32 = 0.04 * (2.0 * (fSlow45 - F32::floor(fSlow45)) + -1.0);
		let mut fSlow47: F32 = self.fHslider26;
		let mut fSlow48: F32 = self.fHslider27;
		let mut fSlow49: F32 = self.fHslider28;
		let mut fSlow50: F32 = self.fHslider29;
		let mut fSlow51: F32 = self.fHslider30;
		let mut fSlow52: F32 = self.fHslider31;
		let mut fSlow53: F32 = self.fHslider32;
		let mut fSlow54: F32 = self.fHslider33;
		let mut fSlow55: F32 = self.fHslider34;
		let mut fSlow56: F32 = self.fHslider35;
		let mut fSlow57: F32 = self.fHslider36;
		let mut fSlow58: F32 = self.fHslider37;
		let mut fSlow59: F32 = self.fHslider38;
		let mut fSlow60: F32 = self.fHslider39;
		let mut fSlow61: F32 = self.fHslider40;
		let mut fSlow62: F32 = self.fHslider41;
		let mut fSlow63: F32 = self.fHslider42;
		let mut fSlow64: F32 = self.fHslider43;
		let mut fTemp45: F32 = self.fTempPerm4;
		let mut fSlow65: F32 = 43758.547 * F32::sin(fSlow10 + 156.466);
		let mut fSlow66: F32 = 0.0057762265 * (2.0 * (fSlow65 - F32::floor(fSlow65)) + -1.0);
		let mut iSlow67: i32 = (self.fCheckbox0) as i32;
		let mut fSlow68: F32 = self.fHslider44;
		let mut fSlow69: F32 = self.fHslider45;
		let mut fSlow70: F32 = 0.0038222559 * self.fHslider46;
		let mut fTemp53: F32 = self.fTempPerm5;
		let mut fSlow71: F32 = ((fSlow21 > 0.4) as i32) as u32 as F32;
		let mut iSlow72: i32 = (fSlow71 != 0.0) as i32;
		let mut fSlow73: F32 = F32::exp(0.6931472 * F32::floor(15.5 - 11.0 * F32::max(0.0, F32::min(1.0, 1.6666666 * (fSlow21 + -0.4)))));
		let mut fSlow74: F32 = fSlow71 / fSlow73;
		let mut fTemp56: F32 = self.fTempPerm6;
		let mut fSlow75: F32 = self.fHslider47;
		let mut fSlow76: F32 = (iSlow38) as F32;
		let mut iSlow77: i32 = (fSlow76 != 0.0) as i32;
		let mut fSlow78: F32 = ((fSlow34 == 4.0) as i32) as u32 as F32;
		let mut iSlow79: i32 = (fSlow78 != 0.0) as i32;
		let mut fSlow80: F32 = ((fSlow34 == 3.0) as i32) as u32 as F32;
		let mut iSlow81: i32 = (fSlow80 != 0.0) as i32;
		let mut fSlow82: F32 = ((fSlow34 == 1.0) as i32) as u32 as F32;
		let mut iSlow83: i32 = (fSlow82 != 0.0) as i32;
		let mut fSlow84: F32 = ((fSlow34 == 2.0) as i32) as u32 as F32;
		let mut iSlow85: i32 = (fSlow84 != 0.0) as i32;
		let mut fTemp65: F32 = self.fTempPerm7;
		let mut fTemp66: F32 = self.fTempPerm8;
		let mut fTemp67: F32 = self.fTempPerm9;
		let mut fTemp68: F32 = self.fTempPerm10;
		let mut fTemp69: F32 = self.fTempPerm11;
		let mut fTemp70: F32 = self.fTempPerm12;
		let mut fTemp71: F32 = self.fTempPerm13;
		let mut fSlow86: F32 = self.fHslider48;
		let mut fSlow87: F32 = self.fHslider49;
		let mut fTemp72: F32 = self.fTempPerm14;
		let mut fTemp73: F32 = self.fTempPerm15;
		let mut fSlow88: F32 = (iSlow35) as F32;
		let mut iSlow89: i32 = (fSlow88 != 0.0) as i32;
		let mut fSlow90: F32 = self.fHslider50;
		let mut fSlow91: F32 = self.fHslider51;
		let mut fTemp74: F32 = self.fTempPerm16;
		let mut fTemp75: F32 = self.fTempPerm17;
		let mut fTemp76: F32 = self.fTempPerm18;
		let mut fTemp77: F32 = self.fTempPerm19;
		let mut fTemp78: F32 = self.fTempPerm20;
		let mut fTemp79: F32 = self.fTempPerm21;
		let mut fTemp80: F32 = self.fTempPerm22;
		let mut fTemp81: F32 = self.fTempPerm23;
		let mut fTemp82: F32 = self.fTempPerm24;
		let mut fTemp83: F32 = self.fTempPerm25;
		let mut fTemp84: F32 = self.fTempPerm26;
		let mut fTemp85: F32 = self.fTempPerm27;
		let mut fTemp86: F32 = self.fTempPerm28;
		let mut fTemp87: F32 = self.fTempPerm29;
		let mut fTemp88: F32 = self.fTempPerm30;
		let mut fTemp89: F32 = self.fTempPerm31;
		let mut fTemp90: F32 = self.fTempPerm32;
		let mut fTemp91: F32 = self.fTempPerm33;
		let mut fTemp92: F32 = self.fTempPerm34;
		let mut fTemp93: F32 = self.fTempPerm35;
		let mut fTemp94: F32 = self.fTempPerm36;
		let mut fTemp95: F32 = self.fTempPerm37;
		let mut fTemp96: F32 = self.fTempPerm38;
		let mut fTemp97: F32 = self.fTempPerm39;
		let mut fTemp98: F32 = self.fTempPerm40;
		let mut fTemp99: F32 = self.fTempPerm41;
		let mut fTemp100: F32 = self.fTempPerm42;
		let mut fTemp101: F32 = self.fTempPerm43;
		let mut fTemp102: F32 = self.fTempPerm44;
		let mut fTemp103: F32 = self.fTempPerm45;
		let mut fTemp104: F32 = self.fTempPerm46;
		let mut fTemp105: F32 = self.fTempPerm47;
		let mut fTemp106: F32 = self.fTempPerm48;
		let mut fTemp107: F32 = self.fTempPerm49;
		let mut fTemp108: F32 = self.fTempPerm50;
		let mut fTemp109: F32 = self.fTempPerm51;
		let mut fTemp110: F32 = self.fTempPerm52;
		let mut fTemp111: F32 = self.fTempPerm53;
		let mut fTemp112: F32 = self.fTempPerm54;
		let mut fTemp113: F32 = self.fTempPerm55;
		let mut fTemp114: F32 = self.fTempPerm56;
		let mut fTemp115: F32 = self.fTempPerm57;
		let mut fTemp116: F32 = self.fTempPerm58;
		let mut fTemp117: F32 = self.fTempPerm59;
		let mut fTemp118: F32 = self.fTempPerm60;
		let mut fTemp119: F32 = self.fTempPerm61;
		let mut fTemp120: F32 = self.fTempPerm62;
		let mut fTemp121: F32 = self.fTempPerm63;
		let mut fTemp122: F32 = self.fTempPerm64;
		let mut fTemp123: F32 = self.fTempPerm65;
		let mut fTemp124: F32 = self.fTempPerm66;
		let mut fTemp125: F32 = self.fTempPerm67;
		let mut fTemp126: F32 = self.fTempPerm68;
		let mut fTemp127: F32 = self.fTempPerm69;
		let mut fTemp128: F32 = self.fTempPerm70;
		let mut fTemp129: F32 = self.fTempPerm71;
		let mut fTemp130: F32 = self.fTempPerm72;
		let mut fTemp131: F32 = self.fTempPerm73;
		let mut fTemp132: F32 = self.fTempPerm74;
		let mut fTemp133: F32 = self.fTempPerm75;
		let mut fTemp134: F32 = self.fTempPerm76;
		let mut fTemp135: F32 = self.fTempPerm77;
		let mut fTemp136: F32 = self.fTempPerm78;
		let mut fTemp137: F32 = self.fTempPerm79;
		let mut fTemp138: F32 = self.fTempPerm80;
		let mut fTemp139: F32 = self.fTempPerm81;
		let mut fTemp140: F32 = self.fTempPerm82;
		let mut fTemp141: F32 = self.fTempPerm83;
		let mut fTemp142: F32 = self.fTempPerm84;
		let mut fTemp143: F32 = self.fTempPerm85;
		let mut fTemp144: F32 = self.fTempPerm86;
		let mut fTemp145: F32 = self.fTempPerm87;
		let mut fTemp146: F32 = self.fTempPerm88;
		let mut fTemp147: F32 = self.fTempPerm89;
		let mut fTemp148: F32 = self.fTempPerm90;
		let mut fTemp149: F32 = self.fTempPerm91;
		let mut fTemp150: F32 = self.fTempPerm92;
		let mut fTemp151: F32 = self.fTempPerm93;
		let mut fTemp152: F32 = self.fTempPerm94;
		let mut fTemp153: F32 = self.fTempPerm95;
		let mut fTemp154: F32 = self.fTempPerm96;
		let mut fTemp155: F32 = self.fTempPerm97;
		let mut fTemp156: F32 = self.fTempPerm98;
		let mut fTemp157: F32 = self.fTempPerm99;
		let mut fTemp158: F32 = self.fTempPerm100;
		let mut fTemp159: F32 = self.fTempPerm101;
		let mut fSlow92: F32 = self.fHslider52;
		let mut fSlow93: F32 = self.fHslider53;
		let mut fTemp160: F32 = self.fTempPerm102;
		let mut fTemp161: F32 = self.fTempPerm103;
		let mut fTemp162: F32 = self.fTempPerm104;
		let mut fTemp163: F32 = self.fTempPerm105;
		let mut fTemp164: F32 = self.fTempPerm106;
		let mut iTemp165: i32 = self.iTempPerm107;
		let mut fTemp166: F32 = self.fTempPerm108;
		let mut fTemp167: F32 = self.fTempPerm109;
		let mut fTemp168: F32 = self.fTempPerm110;
		let mut fTemp169: F32 = self.fTempPerm111;
		let mut fTemp170: F32 = self.fTempPerm112;
		let mut fTemp171: F32 = self.fTempPerm113;
		let mut fTemp172: F32 = self.fTempPerm114;
		let mut fTemp173: F32 = self.fTempPerm115;
		let mut fTemp175: F32 = self.fTempPerm116;
		let mut fTemp176: F32 = self.fTempPerm117;
		let mut fTemp177: F32 = self.fTempPerm118;
		let mut fTemp178: F32 = self.fTempPerm119;
		let mut fTemp179: F32 = self.fTempPerm120;
		let mut fTemp180: F32 = self.fTempPerm121;
		let mut fTemp181: F32 = self.fTempPerm122;
		let mut fTemp182: F32 = self.fTempPerm123;
		let mut fTemp183: F32 = self.fTempPerm124;
		let mut fTemp184: F32 = self.fTempPerm125;
		let mut fTemp185: F32 = self.fTempPerm126;
		let mut fTemp186: F32 = self.fTempPerm127;
		let mut fTemp187: F32 = self.fTempPerm128;
		let mut fTemp188: F32 = self.fTempPerm129;
		let mut fTemp189: F32 = self.fTempPerm130;
		let mut fTemp190: F32 = self.fTempPerm131;
		let mut fTemp191: F32 = self.fTempPerm132;
		let mut fTemp192: F32 = self.fTempPerm133;
		let mut fTemp193: F32 = self.fTempPerm134;
		let mut fTemp194: F32 = self.fTempPerm135;
		let mut fTemp195: F32 = self.fTempPerm136;
		let mut fTemp196: F32 = self.fTempPerm137;
		let mut fTemp197: F32 = self.fTempPerm138;
		let mut fTemp198: F32 = self.fTempPerm139;
		let mut fTemp199: F32 = self.fTempPerm140;
		let mut fTemp200: F32 = self.fTempPerm141;
		let mut fTemp201: F32 = self.fTempPerm142;
		let mut fTemp202: F32 = self.fTempPerm143;
		let mut fTemp203: F32 = self.fTempPerm144;
		let mut fTemp204: F32 = self.fTempPerm145;
		let mut fTemp205: F32 = self.fTempPerm146;
		let mut fTemp206: F32 = self.fTempPerm147;
		let mut fTemp207: F32 = self.fTempPerm148;
		let mut fTemp208: F32 = self.fTempPerm149;
		let mut fTemp209: F32 = self.fTempPerm150;
		let mut fTemp210: F32 = self.fTempPerm151;
		let mut fTemp211: F32 = self.fTempPerm152;
		let mut fTemp212: F32 = self.fTempPerm153;
		let mut fTemp213: F32 = self.fTempPerm154;
		let mut fTemp214: F32 = self.fTempPerm155;
		let mut fTemp215: F32 = self.fTempPerm156;
		let mut fTemp216: F32 = self.fTempPerm157;
		let mut fTemp217: F32 = self.fTempPerm158;
		let mut fTemp218: F32 = self.fTempPerm159;
		let mut fTemp219: F32 = self.fTempPerm160;
		let mut fTemp220: F32 = self.fTempPerm161;
		let mut fTemp221: F32 = self.fTempPerm162;
		let mut fTemp222: F32 = self.fTempPerm163;
		let mut fTemp223: F32 = self.fTempPerm164;
		let mut fTemp224: F32 = self.fTempPerm165;
		let mut fTemp225: F32 = self.fTempPerm166;
		let mut fTemp226: F32 = self.fTempPerm167;
		let mut fTemp227: F32 = self.fTempPerm168;
		let mut fTemp228: F32 = self.fTempPerm169;
		let mut fTemp229: F32 = self.fTempPerm170;
		let mut fTemp230: F32 = self.fTempPerm171;
		let mut fSlow94: F32 = self.fHslider54;
		let mut fSlow95: F32 = self.fHslider55;
		let mut fSlow96: F32 = self.fHslider56;
		let mut fSlow97: F32 = self.fHslider57;
		let mut fSlow98: F32 = self.fHslider58;
		let mut fSlow99: F32 = self.fEntry1;
		let mut iSlow100: i32 = (fSlow99 == 2.0) as i32;
		let mut iSlow101: i32 = (fSlow99 == 1.0) as i32;
		let mut iSlow102: i32 = i32::wrapping_add(i32::wrapping_add(i32::wrapping_mul(58, iSlow101), i32::wrapping_mul(113, iSlow100)), (i32::wrapping_add((self.fEntry2) as i32, -1)) % (i32::wrapping_add(i32::wrapping_mul(58, (fSlow99 == 0.0) as i32), i32::wrapping_add(i32::wrapping_mul(55, iSlow101), i32::wrapping_mul(51, iSlow100)))));
		let mut fSlow103: F32 = 43758.547 * F32::sin(fSlow10 + 938.796);
		let mut fSlow104: F32 = 0.1 * (2.0 * (fSlow103 - F32::floor(fSlow103)) + -1.0);
		let mut fSlow105: F32 = self.fHslider59;
		let mut fSlow106: F32 = self.fHslider60;
		let mut fSlow107: F32 = self.fHslider61;
		let mut fSlow108: F32 = self.fHslider62;
		let mut fSlow109: F32 = self.fHslider63;
		let mut fSlow110: F32 = self.fHslider64;
		let mut fSlow111: F32 = self.fHslider65;
		let mut fSlow112: F32 = self.fEntry3;
		let mut iSlow113: i32 = (fSlow112 == 2.0) as i32;
		let mut iSlow114: i32 = (fSlow112 == 1.0) as i32;
		let mut iSlow115: i32 = i32::wrapping_add(i32::wrapping_add(i32::wrapping_mul(58, iSlow114), i32::wrapping_mul(113, iSlow113)), (i32::wrapping_add((self.fEntry4) as i32, -1)) % (i32::wrapping_add(i32::wrapping_mul(58, (fSlow112 == 0.0) as i32), i32::wrapping_add(i32::wrapping_mul(55, iSlow114), i32::wrapping_mul(51, iSlow113)))));
		let mut fSlow116: F32 = 43758.547 * F32::sin(fSlow10 + 1017.029);
		let mut fSlow117: F32 = 0.1 * (2.0 * (fSlow116 - F32::floor(fSlow116)) + -1.0);
		let mut fSlow118: F32 = self.fHslider66;
		let mut fSlow119: F32 = self.fHslider67;
		let mut fSlow120: F32 = unsafe { ftbl0VoiceDspSIG0[(std::cmp::max(0, std::cmp::min(iSlow115, 163))) as usize] };
		let mut fSlow121: F32 = self.fHslider68;
		let mut fSlow122: F32 = self.fHslider69;
		let mut fSlow123: F32 = unsafe { ftbl0VoiceDspSIG0[(std::cmp::max(0, std::cmp::min(iSlow102, 163))) as usize] };
		let mut fSlow124: F32 = self.fHslider70;
		let mut fSlow125: F32 = self.fHslider71;
		let mut fSlow126: F32 = 43758.547 * F32::sin(fSlow10 + 625.864);
		let mut fSlow127: F32 = 0.1 * (2.0 * (fSlow126 - F32::floor(fSlow126)) + -1.0);
		let mut fSlow128: F32 = self.fHslider72;
		let mut fSlow129: F32 = self.fHslider73;
		let mut fSlow130: F32 = self.fHslider74;
		let mut fSlow131: F32 = self.fHslider75;
		let mut fSlow132: F32 = self.fHslider76;
		let mut fSlow133: F32 = 43758.547 * F32::sin(fSlow10 + 782.33);
		let mut fSlow134: F32 = 0.1 * (2.0 * (fSlow133 - F32::floor(fSlow133)) + -1.0);
		let mut fSlow135: F32 = self.fHslider77;
		let mut fSlow136: F32 = self.fHslider78;
		let mut fSlow137: F32 = self.fHslider79;
		let mut fSlow138: F32 = self.fHslider80;
		let mut fSlow139: F32 = self.fHslider81;
		let mut fSlow140: F32 = self.fHslider82;
		let mut fSlow141: F32 = 43758.547 * F32::sin(fSlow10 + 704.097);
		let mut fSlow142: F32 = 0.1 * (2.0 * (fSlow141 - F32::floor(fSlow141)) + -1.0);
		let mut fSlow143: F32 = self.fHslider83;
		let mut fSlow144: F32 = self.fHslider84;
		let mut fTemp253: F32 = self.fTempPerm172;
		let mut fTemp254: F32 = self.fTempPerm173;
		let mut fTemp255: F32 = self.fTempPerm174;
		let mut fTemp256: F32 = self.fTempPerm175;
		let mut fSlow145: F32 = self.fHslider85;
		let mut fSlow146: F32 = self.fHslider86;
		let mut fSlow147: F32 = self.fHslider87;
		let mut fSlow148: F32 = self.fHslider88;
		let mut fSlow149: F32 = self.fHslider89;
		let mut fSlow150: F32 = self.fHslider90;
		let mut fSlow151: F32 = self.fHslider91;
		let mut fSlow152: F32 = self.fHslider92;
		let mut fSlow153: F32 = self.fHslider93;
		let mut fSlow154: F32 = self.fHslider94;
		let mut fSlow155: F32 = self.fHslider95;
		let mut fSlow156: F32 = 43758.547 * F32::sin(fSlow10 + 469.398);
		let mut fSlow157: F32 = 0.1 * (2.0 * (fSlow156 - F32::floor(fSlow156)) + -1.0);
		let mut fSlow158: F32 = self.fHslider96;
		let mut fSlow159: F32 = self.fHslider97;
		let mut fSlow160: F32 = self.fHslider98;
		let mut fSlow161: F32 = self.fHslider99;
		let mut fSlow162: F32 = self.fHslider100;
		let mut fSlow163: F32 = self.fHslider101;
		let mut fSlow164: F32 = 43758.547 * F32::sin(fSlow10 + 547.631);
		let mut fSlow165: F32 = 0.15 * (2.0 * (fSlow164 - F32::floor(fSlow164)) + -1.0);
		let mut fSlow166: F32 = self.fEntry5;
		let mut fSlow167: F32 = self.fHslider102;
		let mut fSlow168: F32 = self.fHslider103;
		let mut fSlow169: F32 = 43758.547 * F32::sin(fSlow10 + 860.563);
		let mut fSlow170: F32 = 0.05 * (2.0 * (fSlow169 - F32::floor(fSlow169)) + -1.0);
		let mut fSlow171: F32 = self.fHslider104;
		let mut fSlow172: F32 = self.fHslider105;
		let mut fSlow173: F32 = self.fEntry6;
		let mut fSlow174: F32 = self.fHslider106;
		let mut fSlow175: F32 = self.fHslider107;
		let mut fSlow176: F32 = 1000003.0 * fSlow9;
		let mut fSlow177: F32 = 1048576.0 * (fSlow176 - F32::floor(fSlow176));
		let mut fSlow178: F32 = self.fHslider108;
		let mut fSlow179: F32 = self.fHslider109;
		let mut fSlow180: F32 = self.fHslider110;
		let mut fSlow181: F32 = self.fHslider111;
		let mut fSlow182: F32 = self.fHslider112;
		let mut fSlow183: F32 = self.fHslider113;
		let mut fSlow184: F32 = self.fHslider114;
		let mut fSlow185: F32 = self.fHslider115;
		let mut fSlow186: F32 = self.fHslider116;
		let mut fSlow187: F32 = self.fHslider117;
		let mut fSlow188: F32 = self.fHslider118;
		let mut fSlow189: F32 = self.fHslider119;
		let mut fSlow190: F32 = self.fHslider120;
		let mut fSlow191: F32 = self.fHslider121;
		let mut fSlow192: F32 = self.fHslider122;
		let mut fSlow193: F32 = self.fHslider123;
		let mut iSlow194: i32 = ((F32::abs(fSlow193) > 0.0001) as i32) | ((F32::abs(fSlow192) > 0.0001) as i32);
		let mut fSlow195: F32 = (iSlow194) as F32;
		let mut fSlow196: F32 = self.fEntry7;
		let mut fSlow197: F32 = self.fHslider124;
		let mut fSlow198: F32 = self.fHslider125;
		let mut fSlow199: F32 = self.fHslider126;
		let mut fSlow200: F32 = self.fHslider127;
		let zipped_iterators = outputs0.zip(outputs1).zip(outputs2).zip(outputs3).zip(outputs4).zip(outputs5).zip(outputs6).zip(outputs7).zip(outputs8).zip(outputs9).zip(outputs10).zip(outputs11).zip(outputs12).zip(outputs13).zip(outputs14).zip(outputs15).zip(outputs16).zip(outputs17).zip(outputs18).zip(outputs19).zip(outputs20).zip(outputs21).zip(outputs22).zip(outputs23).zip(outputs24).zip(outputs25).zip(outputs26).zip(outputs27).zip(outputs28).zip(outputs29).zip(outputs30);
		for ((((((((((((((((((((((((((((((output0, output1), output2), output3), output4), output5), output6), output7), output8), output9), output10), output11), output12), output13), output14), output15), output16), output17), output18), output19), output20), output21), output22), output23), output24), output25), output26), output27), output28), output29), output30) in zipped_iterators {
			let mut fRec63: F32 = 0.0;
			self.fVec0[0] = fSlow0;
			let mut iTemp0: i32 = (fSlow0 > self.fVec0[1]) as i32;
			let mut iTemp1: i32 = i32::wrapping_sub(1, iTemp0);
			let mut fTemp2: F32 = (iTemp1) as F32;
			let mut fTemp3: F32 = 1.0 - self.fConst1 * fTemp2;
			self.fRec0[0] = fSlow1 * fTemp3 + self.fConst1 * fTemp2 * self.fRec0[1];
			self.fRec1[0] = fSlow2 * fTemp3 + self.fConst1 * fTemp2 * self.fRec1[1];
			self.fRec2[0] = fSlow3 * fTemp3 + self.fConst1 * fTemp2 * self.fRec2[1];
			self.fRec3[0] = fSlow4 * fTemp3 + self.fConst1 * fTemp2 * self.fRec3[1];
			let mut fTemp4: F32 = 0.001 * self.fRec3[0];
			self.iRec4[0] = i32::wrapping_mul(iTemp1, i32::wrapping_add(self.iRec4[1], 1));
			let mut fTemp5: F32 = (self.iRec4[0]) as F32;
			let mut fTemp6: F32 = self.fConst2 * fTemp5;
			self.fRec5[0] = fSlow5 * fTemp3 + self.fConst1 * fTemp2 * self.fRec5[1];
			let mut fTemp7: F32 = F32::powf(1.0 - F32::max(0.0, F32::min(1.0, (fTemp6 - fTemp4) / F32::max(0.0001, 0.001 * self.fRec2[0]))), 6.0 * self.fRec5[0] + 1.0);
			let mut fTemp8: F32 = F32::min(1.0, self.fConst2 * (fTemp5 / F32::max(1e-05, fTemp4)));
			self.fRec6[0] = if iTemp0 != 0 {fSlow6} else {self.fRec6[1]};
			let mut fTemp9: F32 = 1.0 - self.fRec6[0];
			self.fRec7[0] = fSlow7 * fTemp3 + self.fConst1 * fTemp2 * self.fRec7[1];
			let mut fTemp10: F32 = 1.0 - self.fRec7[0] * fTemp9;
			self.iRec8[0] = std::cmp::max(self.iRec8[1], iTemp0);
			let mut fTemp11: F32 = (self.iRec8[0]) as F32;
			let mut fTemp12: F32 = if (self.fRec0[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec1[0] + self.fRec0[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec1[0]};
			self.fRec9[0] = fSlow8 * fTemp3 + self.fConst1 * fTemp2 * self.fRec9[1];
			let mut fTemp13: F32 = fSlow12 * self.fRec9[0] + 1.0;
			self.fRec10[0] = fSlow13 * fTemp3 + self.fConst1 * fTemp2 * self.fRec10[1];
			self.fRec11[0] = fSlow14 * fTemp3 + self.fConst1 * fTemp2 * self.fRec11[1];
			let mut fTemp14: F32 = if (self.fRec10[0] != 0.0) as i32 != 0 {3.98e+03 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.00025125628 * (self.fRec11[0] + -2e+01)))) + self.fRec10[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 2e+01} else {self.fRec11[0]};
			self.fRec12[0] = fSlow15 * fTemp3 + self.fConst1 * fTemp2 * self.fRec12[1];
			self.fRec13[0] = fSlow16 * fTemp3 + self.fConst1 * fTemp2 * self.fRec13[1];
			let mut fTemp15: F32 = F32::max(0.0, F32::min(1.0, if (self.fRec12[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec13[0] + self.fRec12[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec13[0]}));
			let mut fTemp16: F32 = 1.0 - fTemp15;
			let mut fTemp17: F32 = F32::max(0.0001, 0.001 * fTemp14 * (fSlow18 * self.fRec9[0] + 1.0));
			let mut fTemp18: F32 = fTemp15 * F32::exp(-(self.fConst3 * (fTemp5 / fTemp17)));
			self.fRec14[0] = fSlow19 * fTemp3 + self.fConst1 * fTemp2 * self.fRec14[1];
			self.fRec15[0] = fSlow20 * fTemp3 + self.fConst1 * fTemp2 * self.fRec15[1];
			let mut fTemp19: F32 = F32::max(1e-05, 0.001 * if (self.fRec14[0] != 0.0) as i32 != 0 {1e+01 * F32::max(0.0, F32::min(1.0, 0.1 * self.fRec15[0] + self.fRec14[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec15[0]});
			let mut fTemp20: F32 = F32::min(1.0, self.fConst2 * (fTemp5 / fTemp19));
			let mut fTemp21: F32 = fTemp20 * (fTemp18 + fTemp16 * F32::exp(-(self.fConst3 * (fTemp5 / F32::max(0.0001, 0.001 * fTemp14 * fTemp13 * F32::powf(1e+01, -2.0 * fTemp12))))));
			if iSlow23 != 0 {
				iTemp22 = (F32::floor(fTemp5 + 0.5) % fSlow24 == 0.0) as i32;
				fTemp23 = fTemp5 + 1.0;
			}
				if (iSlow40 & iSlow29) | iSlow23 != 0 {
					fTemp24 = F32::max(0.0001, 0.001 * fTemp14 * F32::powf(1e+01, -(2.0 * fTemp12)) * fTemp13);
				}
					if iSlow23 != 0 {
						self.fRec16[0] = if iTemp22 != 0 {F32::min(1.0, self.fConst2 * (fTemp23 / fTemp19)) * (fTemp16 * F32::exp(-(self.fConst3 * (fTemp23 / fTemp24))) + fTemp15 * F32::exp(-(self.fConst3 * (fTemp23 / fTemp17))))} else {self.fRec16[1]};
						fTemp25 = fSlow22 * self.fRec16[0];
					}
						let mut fTemp26: F32 = fTemp21 + fSlow22 * (fTemp25 - fTemp21);
						let mut fTemp27: F32 = F32::powf(1e+01, fSlow42 * self.fRec9[0]);
						self.fRec17[0] = fSlow43 * fTemp3 + self.fConst1 * fTemp2 * self.fRec17[1];
						self.fRec18[0] = fSlow44 * fTemp3 + self.fConst1 * fTemp2 * self.fRec18[1];
						let mut fTemp28: F32 = 1.0 - fTemp9 * if (self.fRec17[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec18[0] + self.fRec17[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec18[0]};
						let mut fTemp29: F32 = self.fRec6[0] + -0.5;
						self.fRec19[0] = fSlow47 * fTemp3 + self.fConst1 * fTemp2 * self.fRec19[1];
						self.fRec20[0] = fSlow48 * fTemp3 + self.fConst1 * fTemp2 * self.fRec20[1];
						self.fRec21[0] = fSlow49 * fTemp3 + self.fConst1 * fTemp2 * self.fRec21[1];
						self.fRec22[0] = fSlow50 * fTemp3 + self.fConst1 * fTemp2 * self.fRec22[1];
						let mut fTemp30: F32 = 3.0 * F32::max(0.0, F32::min(1.0, if (self.fRec21[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec22[0] + self.fRec21[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec22[0]} * (if (self.fRec19[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec20[0] + self.fRec19[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec20[0]} * fTemp29 + 1.0) + fSlow46 * self.fRec9[0]));
						let mut fTemp31: F32 = 5.0 * F32::max(0.0, F32::min(1.0, fTemp30 + -1.0)) + 1.0;
						let mut fTemp32: F32 = F32::tanh(fTemp31);
						let mut fTemp33: F32 = F32::max(0.0, F32::min(1.0, fTemp30 + -2.0));
						let mut fTemp34: F32 = 3.0 * fTemp33 + 1.0;
						self.fRec24[0] = fSlow51 * fTemp3 + self.fConst1 * fTemp2 * self.fRec24[1];
						self.fRec25[0] = fSlow52 * fTemp3 + self.fConst1 * fTemp2 * self.fRec25[1];
						let mut fTemp35: F32 = if (self.fRec24[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec25[0] + self.fRec24[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec25[0]};
						self.fRec26[0] = fSlow53 * fTemp3 + self.fConst1 * fTemp2 * self.fRec26[1];
						self.fRec27[0] = fSlow54 * fTemp3 + self.fConst1 * fTemp2 * self.fRec27[1];
						let mut fTemp36: F32 = 0.001 * if (self.fRec26[0] != 0.0) as i32 != 0 {5e+01 * F32::max(0.0, F32::min(1.0, 0.02 * self.fRec27[0] + self.fRec26[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec27[0]};
						let mut iTemp37: i32 = ((fTemp36 > 1e-07) as i32) | ((fTemp35 > 0.0001) as i32);
						self.fRec28[0] = fSlow55 * fTemp3 + self.fConst1 * fTemp2 * self.fRec28[1];
						self.fRec29[0] = fSlow56 * fTemp3 + self.fConst1 * fTemp2 * self.fRec29[1];
						let mut fTemp38: F32 = 1.0 - fTemp9 * if (self.fRec28[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec29[0] + self.fRec28[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec29[0]};
						self.fRec30[0] = fSlow57 * fTemp3 + self.fConst1 * fTemp2 * self.fRec30[1];
						self.fRec31[0] = fSlow58 * fTemp3 + self.fConst1 * fTemp2 * self.fRec31[1];
						let mut fTemp39: F32 = if (self.fRec30[0] != 0.0) as i32 != 0 {4.8e+02 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.0020833334 * (self.fRec31[0] + -2e+01)))) + self.fRec30[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 2e+01} else {self.fRec31[0]};
						self.fRec32[0] = fSlow59 * fTemp3 + self.fConst1 * fTemp2 * self.fRec32[1];
						self.fRec33[0] = fSlow60 * fTemp3 + self.fConst1 * fTemp2 * self.fRec33[1];
						let mut fTemp40: F32 = if (self.fRec32[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec33[0] + self.fRec32[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec33[0]};
						let mut fTemp41: F32 = 1.0 - fTemp40;
						self.fRec34[0] = fSlow61 * fTemp3 + self.fConst1 * fTemp2 * self.fRec34[1];
						self.fRec35[0] = fSlow62 * fTemp3 + self.fConst1 * fTemp2 * self.fRec35[1];
						let mut fTemp42: F32 = if (self.fRec34[0] != 0.0) as i32 != 0 {19.0 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.05263158 * (self.fRec35[0] + -1.0)))) + self.fRec34[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 1.0} else {self.fRec35[0]};
						self.fRec36[0] = fSlow63 * fTemp3 + self.fConst1 * fTemp2 * self.fRec36[1];
						self.fRec37[0] = fSlow64 * fTemp3 + self.fConst1 * fTemp2 * self.fRec37[1];
						let mut fTemp43: F32 = if (self.fRec36[0] != 0.0) as i32 != 0 {1.2e+02 * F32::max(0.0, F32::min(1.0, 0.008333334 * self.fRec37[0] + self.fRec36[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec37[0]};
						let mut fTemp44: F32 = fTemp43 * (fTemp40 * F32::exp(-(self.fConst6 * (fTemp5 / F32::max(0.0001, 0.001 * fTemp42)))) + fTemp41 * F32::exp(-(self.fConst6 * (fTemp5 / F32::max(0.0001, 0.001 * fTemp39)))));
						if iSlow23 != 0 {
							self.fRec38[0] = if iTemp22 != 0 {fTemp44} else {self.fRec38[1]};
							fTemp45 = fSlow22 * self.fRec38[0];
						}
							self.fRec39[0] = fSlow68 * fTemp3 + self.fConst1 * fTemp2 * self.fRec39[1];
							self.fRec40[0] = fSlow69 * fTemp3 + self.fConst1 * fTemp2 * self.fRec40[1];
							let mut fTemp46: F32 = if (self.fRec39[0] != 0.0) as i32 != 0 {1.98e+03 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.0005050505 * (self.fRec40[0] + -2e+01)))) + self.fRec39[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 2e+01} else {self.fRec40[0]};
							let mut fTemp47: F32 = if iSlow67 != 0 {fSlow70 * fTemp46} else {fTemp46} * F32::exp(fSlow66 * self.fRec9[0]);
							let mut fTemp48: F32 = fTemp47 * F32::exp(0.057762265 * (fTemp44 + fSlow22 * (fTemp45 - fTemp44)) * fTemp38);
							let mut fTemp49: F32 = fTemp9 * fTemp35;
							let mut fTemp50: F32 = F32::exp(-(1.3862944 * fTemp49));
							let mut fTemp51: F32 = F32::max(0.0, fTemp6 - fTemp36);
							let mut fTemp52: F32 = fTemp43 * (fTemp40 * F32::exp(-(3.0 * (fTemp51 / F32::max(0.0001, 0.001 * fTemp42 * fTemp50)))) + fTemp41 * F32::exp(-(3.0 * (fTemp51 / F32::max(0.0001, 0.001 * fTemp39 * fTemp50)))));
							if iSlow23 != 0 {
								self.fRec41[0] = if iTemp22 != 0 {fTemp52} else {self.fRec41[1]};
								fTemp53 = fSlow22 * self.fRec41[0];
							}
								let mut fTemp54: F32 = F32::min(self.fConst5, if iTemp37 != 0 {fTemp47 * F32::exp(0.057762265 * fTemp38 * (fTemp52 + fSlow22 * (fTemp53 - fTemp52)))} else {fTemp48});
								let mut fTemp55: F32 = self.fRec23[1] + self.fConst2 * fTemp54;
								self.fRec23[0] = if iTemp0 != 0 {0.0} else {fTemp55 - F32::floor(fTemp55)};
								if iSlow72 != 0 {
									fTemp56 = fSlow74 * F32::floor(fSlow73 * self.fRec23[0]);
								}
									let mut fTemp57: F32 = self.fRec23[0] + fSlow71 * (fTemp56 - self.fRec23[0]);
									let mut fTemp58: F32 = F32::max(0.0, F32::min(1.0, fTemp30));
									let mut fTemp59: F32 = 1.0 - fTemp58;
									let mut fTemp60: F32 = F32::tanh((fTemp59 * F32::sin(6.2831855 * fTemp57) + fTemp58 * (1.0 - 4.0 * F32::abs(fTemp57 + (-0.25 - F32::floor(fTemp57 + 0.25))))) * fTemp31);
									let mut fTemp61: F32 = F32::min(1.0, 4.0 * fTemp33);
									let mut fTemp62: F32 = 1.0 - fTemp61;
									let mut fTemp63: F32 = fTemp62 * fTemp60 / fTemp32 + fTemp61 * F32::sin(1.5707964 * (fTemp60 * fTemp34 / fTemp32));
									self.fRec42[0] = fSlow75 * fTemp3 + self.fConst1 * fTemp2 * self.fRec42[1];
									let mut fTemp64: F32 = self.fRec42[0] * fTemp63 * fTemp28 * fTemp27 * fTemp26;
									if (iSlow40 & (iSlow77 & iSlow85)) | ((iSlow40 & (iSlow77 & iSlow83)) | ((iSlow40 & (iSlow77 & iSlow81)) | (iSlow40 & (iSlow77 & iSlow79)))) != 0 {
										fTemp65 = F32::tanh(fTemp31 * (F32::sin(6.2831855 * self.fRec23[0]) * fTemp59 + fTemp58 * (1.0 - 4.0 * F32::abs(self.fRec23[0] + (-0.25 - F32::floor(self.fRec23[0] + 0.25))))));
										fTemp66 = fTemp61 * F32::sin(1.5707964 * (fTemp34 * fTemp65 / fTemp32));
										fTemp67 = fTemp62 * fTemp65 / fTemp32;
										fTemp68 = fTemp67 + fTemp66;
										self.fVec1[0] = fTemp68;
									}
										if iSlow40 & (iSlow77 & iSlow79) != 0 {
											fTemp69 = F32::exp(-1.3862944 * fTemp49);
											fTemp70 = fTemp43 * (fTemp40 * F32::exp(-3.0 * (fTemp51 / F32::max(0.0001, 0.001 * fTemp42 * fTemp69))) + fTemp41 * F32::exp(-3.0 * (fTemp51 / F32::max(0.0001, 0.001 * fTemp39 * fTemp69))));
											fTemp71 = F32::min(self.fConst5, if iTemp37 != 0 {fTemp47 * F32::exp(0.057762265 * fTemp38 * (fTemp70 + fSlow22 * (fTemp53 - fTemp70)))} else {fTemp48});
										}
											if (iSlow40 & (iSlow77 & iSlow81)) | (iSlow40 & (iSlow77 & iSlow79)) != 0 {
												self.fRec43[0] = fSlow86 * fTemp3 + self.fConst1 * fTemp2 * self.fRec43[1];
												self.fRec44[0] = fSlow87 * fTemp3 + self.fConst1 * fTemp2 * self.fRec44[1];
												fTemp72 = F32::max(0.0, F32::min(1.0, if (self.fRec43[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec44[0] + self.fRec43[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec44[0]}));
											}
												if iSlow40 & (iSlow77 & iSlow79) != 0 {
													fTemp73 = 4.0 * fTemp72 + 0.7;
												}
													if (iSlow40 & (iSlow77 & iSlow85)) | ((iSlow40 & (iSlow77 & iSlow83)) | ((iSlow40 & (iSlow77 & iSlow81)) | ((iSlow40 & (iSlow77 & iSlow79)) | (iSlow40 & (iSlow77 & iSlow89))))) != 0 {
														self.fRec45[0] = fSlow90 * fTemp3 + self.fConst1 * fTemp2 * self.fRec45[1];
														self.fRec46[0] = fSlow91 * fTemp3 + self.fConst1 * fTemp2 * self.fRec46[1];
														fTemp74 = if (self.fRec45[0] != 0.0) as i32 != 0 {15.75 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.06349207 * (self.fRec46[0] + -0.25)))) + self.fRec45[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 0.25} else {self.fRec46[0]};
													}
														if iSlow40 & (iSlow77 & iSlow79) != 0 {
															fTemp75 = F32::max(1.0, F32::min(16.0, fTemp74));
															fTemp76 = F32::exp(-(VoiceDsp_faustpower2_f((16.0 - fTemp75) / fTemp73)));
															fTemp77 = fTemp76 * (((16.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp78 = F32::exp(-(VoiceDsp_faustpower2_f((15.0 - fTemp75) / fTemp73)));
															fTemp79 = fTemp78 * (((15.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp80 = F32::exp(-(VoiceDsp_faustpower2_f((14.0 - fTemp75) / fTemp73)));
															fTemp81 = fTemp80 * (((14.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp82 = F32::exp(-(VoiceDsp_faustpower2_f((11.0 - fTemp75) / fTemp73)));
															fTemp83 = fTemp82 * (((11.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp84 = F32::exp(-(VoiceDsp_faustpower2_f((1e+01 - fTemp75) / fTemp73)));
															fTemp85 = fTemp84 * (((1e+01 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp86 = F32::exp(-(VoiceDsp_faustpower2_f((9.0 - fTemp75) / fTemp73)));
															fTemp87 = fTemp86 * (((9.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp88 = (((8.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp89 = F32::exp(-(VoiceDsp_faustpower2_f((8.0 - fTemp75) / fTemp73)));
															fTemp90 = F32::exp(-(VoiceDsp_faustpower2_f((7.0 - fTemp75) / fTemp73)));
															fTemp91 = fTemp90 * (((7.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp92 = ((fTemp71 < self.fConst7) as i32) as u32 as F32;
															fTemp93 = F32::exp(-(VoiceDsp_faustpower2_f((1.0 - fTemp75) / fTemp73)));
															fTemp94 = (((2.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp95 = F32::exp(-(VoiceDsp_faustpower2_f((2.0 - fTemp75) / fTemp73)));
															fTemp96 = F32::exp(-(VoiceDsp_faustpower2_f((5.0 - fTemp75) / fTemp73)));
															fTemp97 = fTemp96 * (((5.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp98 = (((4.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp99 = F32::exp(-(VoiceDsp_faustpower2_f((4.0 - fTemp75) / fTemp73)));
															fTemp100 = (((3.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp101 = F32::exp(-(VoiceDsp_faustpower2_f((3.0 - fTemp75) / fTemp73)));
															fTemp102 = F32::exp(-(VoiceDsp_faustpower2_f((6.0 - fTemp75) / fTemp73)));
															fTemp103 = fTemp102 * (((6.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp104 = (((12.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp105 = F32::exp(-(VoiceDsp_faustpower2_f((12.0 - fTemp75) / fTemp73)));
															fTemp106 = F32::exp(-(VoiceDsp_faustpower2_f((13.0 - fTemp75) / fTemp73)));
															fTemp107 = fTemp106 * (((13.0 * fTemp71) < self.fConst7) as i32) as u32 as F32;
															fTemp108 = 6.2831855 * (self.fRec23[0] + (0.5 - F32::floor(self.fRec23[0] + 0.5)));
															fTemp109 = F32::cos(fTemp108);
															fTemp110 = VoiceDsp_faustpower2_f(fTemp109);
															fTemp111 = 2.0 * fTemp110 + -1.0;
															fTemp112 = 1.0 - fTemp111;
															fTemp113 = fTemp111 - (1.0 - 4.0 * fTemp110 * fTemp112);
															fTemp114 = fTemp112 - fTemp113;
															fTemp115 = 2.0 * fTemp110 * (2.0 * fTemp114 + 1.0) + -1.0;
															fTemp116 = fTemp113 + fTemp115;
															fTemp117 = 4.0 * fTemp110;
															fTemp118 = 2.0 - fTemp117;
															fTemp119 = fTemp118 + 1.0;
															fTemp120 = fTemp119 + 1.0;
															fTemp121 = 3.0 - 4.0 * fTemp110 * fTemp120;
															fTemp122 = fTemp119 + fTemp121;
															fTemp123 = F32::sin(fTemp108);
															fTemp124 = 1.0 - fTemp110 * (fTemp120 + fTemp122);
															fTemp125 = 4.0 * fTemp122 + 16.0 * fTemp124;
															fTemp126 = fTemp110 * fTemp125;
															fTemp127 = 4.0 * fTemp124;
															fTemp128 = fTemp127 + (1.0 - fTemp126);
															fTemp129 = fTemp125 + 4.0 * fTemp128;
															fTemp130 = fTemp125 + fTemp129;
															fTemp131 = fTemp127 + (2.0 - fTemp110 * fTemp130);
															fTemp132 = fTemp129 + 4.0 * fTemp131;
															fTemp133 = fTemp130 + fTemp132;
															fTemp134 = fTemp127 + (3.0 - fTemp110 * fTemp133);
															fTemp135 = fTemp132 + 4.0 * fTemp134;
															fTemp136 = fTemp123 * fTemp109;
															fTemp137 = fTemp114 + (1.0 - fTemp116);
															fTemp138 = fTemp116 - (1.0 - 4.0 * fTemp110 * fTemp137);
															fTemp139 = fTemp137 - fTemp138;
															fTemp140 = 2.0 * fTemp110 * (2.0 * fTemp139 + 1.0) + -1.0;
															fTemp141 = fTemp138 + fTemp140;
															fTemp142 = fTemp139 + (1.0 - fTemp141);
															fTemp143 = fTemp141 - (1.0 - 4.0 * fTemp110 * fTemp142);
															fTemp144 = 2.0 * fTemp110 * (2.0 * (fTemp142 - fTemp143) + 1.0) + -1.0;
															fTemp145 = 0.98078525 * fTemp123 + 0.19509032 * fTemp109;
															fTemp146 = 1.4142135 * fTemp136 + 0.70710677 * fTemp111;
															fTemp147 = fTemp117 + -1.0;
															fTemp148 = 2.0 * fTemp111 + -1.0;
															fTemp149 = 0.98078525 * fTemp109 * fTemp148 - 0.19509032 * fTemp123 * fTemp147;
														}
															if (iSlow40 & (iSlow77 & iSlow85)) | ((iSlow40 & (iSlow77 & iSlow83)) | ((iSlow40 & (iSlow77 & iSlow81)) | ((iSlow40 & (iSlow77 & iSlow79)) | (iSlow40 & (iSlow77 & iSlow89))))) != 0 {
																self.fRec47[0] = fSlow36 * fTemp3 + self.fConst1 * fTemp2 * self.fRec47[1];
																self.fRec48[0] = fSlow37 * fTemp3 + self.fConst1 * fTemp2 * self.fRec48[1];
																fTemp150 = F32::max(0.0, F32::min(1.0, if (self.fRec47[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec48[0] + self.fRec47[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec48[0]}));
															}
																if iSlow40 & (iSlow77 & iSlow79) != 0 {
																	fTemp151 = fSlow78 * (fTemp68 + fTemp150 * (1.12 * ((fTemp107 * (0.19509032 * fTemp123 * (fTemp110 * fTemp132 + -1.0) + 0.98078525 * fTemp109 * (1.0 - 2.0 * fTemp143)) + fTemp87 * (0.98078525 * fTemp123 * (fTemp126 + -1.0) - 0.19509032 * fTemp109 * (1.0 - 2.0 * fTemp138)) + fTemp103 * (1.4142135 * fTemp136 * fTemp121 + 0.70710677 * fTemp115) + fTemp101 * fTemp149 * fTemp100 + fTemp95 * fTemp146 * fTemp94 + fTemp93 * fTemp145 * fTemp92 + fTemp85 * (1.4142135 * fTemp136 * fTemp128 + 0.70710677 * fTemp140) + fTemp83 * (0.19509032 * fTemp123 * (fTemp110 * fTemp129 + -1.0) - 0.98078525 * fTemp109 * (2.0 * fTemp141 + -1.0)) + fTemp79 * (0.98078525 * fTemp123 * (fTemp110 * fTemp135 + -1.0) + 0.19509032 * fTemp109 * (2.0 * (fTemp143 + fTemp144) + -1.0)) + fTemp81 * (1.4142135 * fTemp136 * fTemp134 + 0.70710677 * fTemp144) + 2.0 * fTemp136 * (fTemp99 * fTemp118 * fTemp98 + fTemp105 * fTemp131 * fTemp104 - (4.0 * fTemp89 * fTemp124 * fTemp88 + fTemp77 * (4.0 * (fTemp124 + 1.0) - fTemp110 * (fTemp133 + fTemp135)))) - (fTemp97 * (0.19509032 * fTemp123 * (4.0 * fTemp110 * fTemp119 + -1.0) + 0.98078525 * fTemp109 * (1.0 - 2.0 * fTemp113)) + fTemp91 * (0.98078525 * fTemp123 * (4.0 * fTemp110 * fTemp122 + -1.0) + 0.19509032 * fTemp109 * (2.0 * fTemp116 + -1.0)))) / F32::sqrt(F32::max(1e-06, VoiceDsp_faustpower2_f(fTemp107) + VoiceDsp_faustpower2_f(fTemp105 * fTemp104) + VoiceDsp_faustpower2_f(fTemp103) + VoiceDsp_faustpower2_f(fTemp101 * fTemp100) + VoiceDsp_faustpower2_f(fTemp99 * fTemp98) + VoiceDsp_faustpower2_f(fTemp97) + VoiceDsp_faustpower2_f(fTemp95 * fTemp94) + VoiceDsp_faustpower2_f(fTemp93 * fTemp92) + VoiceDsp_faustpower2_f(fTemp91) + VoiceDsp_faustpower2_f(fTemp89 * fTemp88) + VoiceDsp_faustpower2_f(fTemp87) + VoiceDsp_faustpower2_f(fTemp85) + VoiceDsp_faustpower2_f(fTemp83) + VoiceDsp_faustpower2_f(fTemp81) + VoiceDsp_faustpower2_f(fTemp79) + VoiceDsp_faustpower2_f(fTemp77)))) - fTemp68));
																}
																	if iSlow40 & (iSlow77 & iSlow81) != 0 {
																		fTemp152 = self.fRec23[0] * F32::max(1.0, fTemp74);
																		fTemp153 = fSlow80 * (fTemp68 + fTemp150 * (2.4 * F32::powf(1.0 - self.fRec23[0], 7.0 * fTemp72 + 1.0) * F32::sin(6.2831855 * (fTemp152 - F32::floor(fTemp152))) - fTemp68));
																	}
																		if iSlow40 & (iSlow77 & iSlow89) != 0 {
																			self.fRec50[0] = fSlow32 * fTemp3 + self.fConst1 * fTemp2 * self.fRec50[1];
																			self.fRec51[0] = fSlow33 * fTemp3 + self.fConst1 * fTemp2 * self.fRec51[1];
																		}
																			if (iSlow40 & (iSlow77 & iSlow85)) | ((iSlow40 & (iSlow77 & iSlow83)) | (iSlow40 & (iSlow77 & iSlow89))) != 0 {
																				fTemp154 = self.fRec52[1] + self.fConst2 * F32::min(self.fConst5, fTemp54 * fTemp74);
																				self.fRec52[0] = if iTemp0 != 0 {0.0} else {fTemp154 - F32::floor(fTemp154)};
																				fTemp155 = F32::sin(6.2831855 * self.fRec52[0]);
																				self.fVec2[0] = fTemp155;
																			}
																				if iSlow40 & (iSlow77 & iSlow89) != 0 {
																					fTemp156 = 1.5 * fTemp155 * VoiceDsp_faustpower2_f(fTemp150) + self.fRec23[0] + 1.6 * self.fRec49[1] * F32::max(0.0, F32::min(1.0, if (self.fRec50[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec51[0] + self.fRec50[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec51[0]}));
																					fTemp157 = F32::floor(fTemp156);
																					fTemp158 = F32::tanh(fTemp31 * (fTemp59 * F32::sin(6.2831855 * (fTemp156 - fTemp157)) + fTemp58 * (1.0 - 4.0 * F32::abs(fTemp156 + (-0.25 - (fTemp157 + F32::floor(fTemp156 + (0.25 - fTemp157))))))));
																					self.fRec49[0] = fTemp62 * fTemp158 / fTemp32 + fTemp61 * F32::sin(1.5707964 * (fTemp34 * fTemp158 / fTemp32));
																					fTemp159 = fSlow88 * self.fRec49[0];
																				}
																					if (iSlow40 & (iSlow77 & iSlow85)) | (iSlow40 & (iSlow77 & iSlow83)) != 0 {
																						self.fRec53[0] = fSlow92 * fTemp3 + self.fConst1 * fTemp2 * self.fRec53[1];
																						self.fRec54[0] = fSlow93 * fTemp3 + self.fConst1 * fTemp2 * self.fRec54[1];
																						fTemp160 = F32::max(0.0, F32::min(1.0, if (self.fRec53[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec54[0] + self.fRec53[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec54[0]}));
																						fTemp161 = 1.0 - fTemp160;
																					}
																						if iSlow40 & (iSlow77 & iSlow83) != 0 {
																							fTemp162 = fTemp66 + fTemp155 + fTemp67;
																							fTemp163 = F32::sin(1.5707964 * fTemp162) * F32::sin(3.1415927 * fTemp155 * fTemp68);
																							fTemp164 = 5.0 * fTemp160;
																							iTemp165 = (fTemp155 > 0.0) as i32;
																							fTemp166 = F32::abs(fTemp68);
																							fTemp167 = 0.7071 * fTemp162 * F32::max(0.0, 1.0 - F32::abs(fTemp164)) + fTemp68 * ((iTemp165) as F32 * F32::max(0.0, 1.0 - F32::abs(fTemp164 + -2.0)) + 1.4142 * fTemp155 * F32::max(0.0, 1.0 - F32::abs(fTemp164 + -1.0))) + (fTemp68 + ((F32::abs(fTemp155) > fTemp166) as i32) as u32 as F32 * (fTemp155 - fTemp68)) * F32::max(0.0, 1.0 - F32::abs(fTemp164 + -3.0)) + fTemp166 * (i32::wrapping_add(i32::wrapping_mul(2, iTemp165), -1)) as F32 * F32::max(0.0, 1.0 - F32::abs(fTemp164 + -4.0));
																							fTemp168 = fSlow82 * (fTemp68 + fTemp150 * (fTemp167 + 1.7 * fTemp163 * F32::max(0.0, 1.0 - F32::abs(-5.0 * fTemp161)) - fTemp68));
																						}
																							if iSlow40 & (iSlow77 & iSlow85) != 0 {
																								self.fRec55[0] = if ((fTemp68 * self.fVec1[1]) < 0.0) as i32 != 0 {fTemp155} else {self.fRec55[1]};
																								fTemp169 = 3.0 * fTemp160;
																								fTemp170 = F32::max(0.0, 1.0 - F32::abs(fTemp169));
																								self.fRec56[0] = if ((fTemp155 * self.fVec2[1]) < 0.0) as i32 != 0 {fTemp68} else {self.fRec56[1]};
																								fTemp171 = self.fRec55[0] * F32::max(0.0, 1.0 - F32::abs(fTemp169 + -1.0)) + 0.7071 * (self.fRec56[0] + self.fRec55[0]) * F32::max(0.0, 1.0 - F32::abs(fTemp169 + -2.0));
																								fTemp172 = fSlow84 * (fTemp68 + fTemp150 * (fTemp171 + self.fRec56[0] * (fTemp170 + 1.4142 * self.fRec55[0] * F32::max(0.0, 1.0 - F32::abs(-3.0 * fTemp161))) - fTemp68));
																							}
																								if iSlow40 & iSlow77 != 0 {
																									fTemp173 = fSlow76 * (fTemp172 + fTemp168 + fTemp159 + fTemp153 + fTemp151);
																								}
																									self.iRec58[0] = i32::wrapping_add(i32::wrapping_mul(1103515245, self.iRec58[1]), 12345);
																									let mut fTemp174: F32 = (self.iRec58[0]) as F32;
																									if iSlow40 != 0 {
																										self.fRec57[0] = 0.5221894 * self.fRec57[3] + 4.656613e-10 * fTemp174 + 2.494956 * self.fRec57[1] - 2.0172658 * self.fRec57[2];
																										self.fRec59[0] = fSlow30 * fTemp3 + self.fConst1 * fTemp2 * self.fRec59[1];
																										self.fRec60[0] = fSlow31 * fTemp3 + self.fConst1 * fTemp2 * self.fRec60[1];
																										fTemp175 = F32::max(0.0, F32::min(1.0, if (self.fRec59[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec60[0] + self.fRec59[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec60[0]})) * (21.6 * (0.049922034 * self.fRec57[0] + 0.0506127 * self.fRec57[2] - (0.095993534 * self.fRec57[1] + 0.004408786 * self.fRec57[3])) + -1.0) + 1.0;
																										fTemp176 = fTemp175 * (fTemp63 + fSlow76 * (fTemp173 - fTemp63));
																									}
																										if iSlow40 & iSlow29 != 0 {
																											fTemp177 = fTemp20 * (fTemp16 * F32::exp(-(self.fConst3 * (fTemp5 / fTemp24))) + fTemp18);
																											self.fRec64[0] = fSlow25 * fTemp3 + self.fConst1 * fTemp2 * self.fRec64[1];
																											self.fRec65[0] = fSlow26 * fTemp3 + self.fConst1 * fTemp2 * self.fRec65[1];
																											fTemp178 = F32::tan(self.fConst8 * F32::max(4e+01, F32::min(self.fConst7, 2e+04 * F32::powf(F32::max(1e-06, self.fRec6[0] * (fTemp177 + fSlow22 * (fTemp25 - fTemp177))), 4.0 * F32::max(0.0, F32::min(1.0, if (self.fRec64[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec65[0] + self.fRec64[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec65[0]}))))));
																											fTemp179 = fTemp178 * (fTemp178 + 1.4142271) + 1.0;
																										}
																											if iSlow40 & (iSlow77 & (iSlow79 & iSlow29)) != 0 {
																												fTemp180 = fTemp76 * (((16.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp181 = fTemp78 * (((15.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp182 = fTemp80 * (((14.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp183 = fTemp106 * (((13.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp184 = fTemp105 * (((12.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp185 = fTemp82 * (((11.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp186 = fTemp84 * (((1e+01 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp187 = fTemp86 * (((9.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp188 = fTemp89 * (((8.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp189 = fTemp90 * (((7.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp190 = fTemp102 * (((6.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp191 = fTemp101 * (((3.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp192 = fTemp99 * (((4.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp193 = fTemp96 * (((5.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp194 = fTemp93 * ((fTemp54 < self.fConst7) as i32) as u32 as F32;
																												fTemp195 = fTemp95 * (((2.0 * fTemp54) < self.fConst7) as i32) as u32 as F32;
																												fTemp196 = 1.0 - fTemp148;
																												fTemp197 = 2.0 * (1.0 - 2.0 * fTemp110 * fTemp196) - fTemp148;
																												fTemp198 = fTemp196 + fTemp197;
																												fTemp199 = 2.0 * fTemp110 * fTemp198 + -1.0;
																												fTemp200 = 2.0 * fTemp199 - fTemp197;
																												fTemp201 = 1.0 - fTemp147;
																												fTemp202 = fTemp147 + 4.0 * fTemp110 * fTemp201;
																												fTemp203 = fTemp201 - fTemp202;
																												fTemp204 = fTemp202 + 4.0 * fTemp110 * fTemp203;
																												fTemp205 = fTemp203 - fTemp204;
																												fTemp206 = fTemp204 + 4.0 * fTemp110 * fTemp205;
																												fTemp207 = fTemp205 - fTemp206;
																												fTemp208 = fTemp206 + 4.0 * fTemp110 * fTemp207;
																												fTemp209 = fTemp207 - fTemp208;
																												fTemp210 = fTemp208 + 4.0 * fTemp110 * fTemp209;
																												fTemp211 = fTemp209 - fTemp210;
																												fTemp212 = fTemp210 + 4.0 * fTemp110 * fTemp211;
																												fTemp213 = fTemp198 - fTemp200;
																												fTemp214 = 2.0 * (1.0 - 2.0 * fTemp110 * fTemp213) - fTemp200;
																												fTemp215 = fTemp213 + fTemp214;
																												fTemp216 = 2.0 * fTemp110 * fTemp215 + -1.0;
																												fTemp217 = 2.0 * fTemp216 - fTemp214;
																												fTemp218 = fTemp215 - fTemp217;
																												fTemp219 = 2.0 * (1.0 - 2.0 * fTemp110 * fTemp218) - fTemp217;
																												fTemp220 = 2.0 * fTemp110 * (fTemp218 + fTemp219) + -1.0;
																												fTemp221 = fSlow78 * (fTemp68 + fTemp150 * (1.12 * ((fTemp181 * (0.98078525 * fTemp123 * fTemp212 + 0.19509032 * fTemp109 * (2.0 * fTemp220 - fTemp219)) + fTemp182 * (1.4142135 * fTemp136 * fTemp211 + 0.70710677 * fTemp220) + fTemp185 * (0.19509032 * fTemp123 * fTemp208 - 0.98078525 * fTemp109 * fTemp217) + fTemp186 * (1.4142135 * fTemp136 * fTemp207 + 0.70710677 * fTemp216) + fTemp194 * fTemp145 + fTemp195 * fTemp146 + fTemp191 * fTemp149 + fTemp190 * (1.4142135 * fTemp136 * fTemp203 + 0.70710677 * fTemp199) + fTemp187 * (0.98078525 * fTemp123 * fTemp206 - 0.19509032 * fTemp109 * fTemp214) + fTemp183 * (0.19509032 * fTemp123 * fTemp210 + 0.98078525 * fTemp109 * fTemp219) + 2.0 * fTemp136 * (fTemp192 * fTemp201 - fTemp188 * fTemp205 + fTemp184 * fTemp209 - fTemp180 * (fTemp211 - fTemp212)) - (fTemp193 * (0.19509032 * fTemp123 * fTemp202 + 0.98078525 * fTemp109 * fTemp197) + fTemp189 * (0.98078525 * fTemp123 * fTemp204 + 0.19509032 * fTemp109 * fTemp200))) / F32::sqrt(F32::max(1e-06, VoiceDsp_faustpower2_f(fTemp195) + VoiceDsp_faustpower2_f(fTemp194) + VoiceDsp_faustpower2_f(fTemp193) + VoiceDsp_faustpower2_f(fTemp192) + VoiceDsp_faustpower2_f(fTemp191) + VoiceDsp_faustpower2_f(fTemp190) + VoiceDsp_faustpower2_f(fTemp189) + VoiceDsp_faustpower2_f(fTemp188) + VoiceDsp_faustpower2_f(fTemp187) + VoiceDsp_faustpower2_f(fTemp186) + VoiceDsp_faustpower2_f(fTemp185) + VoiceDsp_faustpower2_f(fTemp184) + VoiceDsp_faustpower2_f(fTemp183) + VoiceDsp_faustpower2_f(fTemp182) + VoiceDsp_faustpower2_f(fTemp181) + VoiceDsp_faustpower2_f(fTemp180)))) - fTemp68));
																											}
																												if iSlow40 & (iSlow77 & (iSlow85 & iSlow29)) != 0 {
																													fTemp222 = fSlow84 * (fTemp68 + fTemp150 * (self.fRec56[0] * (fTemp170 + 1.4142 * self.fRec55[0] * F32::max(0.0, 1.0 - F32::abs(-(3.0 * fTemp161)))) + fTemp171 - fTemp68));
																												}
																													if iSlow40 & (iSlow77 & (iSlow83 & iSlow29)) != 0 {
																														fTemp223 = fSlow82 * (fTemp68 + fTemp150 * (fTemp167 + 1.7 * fTemp163 * F32::max(0.0, 1.0 - F32::abs(-(5.0 * fTemp161))) - fTemp68));
																													}
																														if iSlow40 & (iSlow77 & iSlow29) != 0 {
																															fTemp224 = fSlow76 * (fTemp159 + fTemp223 + fTemp222 + fTemp153 + fTemp221);
																														}
																															if iSlow40 & iSlow29 != 0 {
																																fTemp225 = (fTemp63 + fSlow76 * (fTemp224 - fTemp63)) * fTemp175;
																																fTemp226 = self.fRec61[1] + fTemp178 * (fTemp225 - self.fRec62[1]);
																																fTemp227 = fTemp226 / fTemp179;
																																self.fRec61[0] = 2.0 * fTemp227 - self.fRec61[1];
																																fTemp228 = self.fRec62[1] + fTemp178 * fTemp226 / fTemp179;
																																self.fRec62[0] = 2.0 * fTemp228 - self.fRec62[1];
																																fRec63 = fTemp228;
																																fTemp229 = fSlow28 * fRec63;
																															}
																																if iSlow40 != 0 {
																																	fTemp230 = fSlow39 * self.fRec42[0] * fTemp28 * fTemp27 * fTemp26 * (fTemp176 + fSlow28 * (fTemp229 - fTemp176));
																																}
																																	*output0 = fTemp11 * (fTemp64 + fSlow39 * (fTemp230 - fTemp64));
																																	self.fRec66[0] = fSlow94 * fTemp3 + self.fConst1 * fTemp2 * self.fRec66[1];
																																	self.fRec67[0] = fSlow95 * fTemp3 + self.fConst1 * fTemp2 * self.fRec67[1];
																																	self.fRec68[0] = fSlow96 * fTemp3 + self.fConst1 * fTemp2 * self.fRec68[1];
																																	self.fRec70[0] = fSlow97 * fTemp3 + self.fConst1 * fTemp2 * self.fRec70[1];
																																	self.fRec71[0] = fSlow98 * fTemp3 + self.fConst1 * fTemp2 * self.fRec71[1];
																																	let mut fTemp231: F32 = F32::max(0.005, 0.001 * if (self.fRec70[0] != 0.0) as i32 != 0 {1995.0 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.0005012531 * (self.fRec71[0] + -5.0)))) + self.fRec70[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 5.0} else {self.fRec71[0]});
																																	self.fRec72[0] = fSlow105 * fTemp3 + self.fConst1 * fTemp2 * self.fRec72[1];
																																	self.fRec73[0] = fSlow106 * fTemp3 + self.fConst1 * fTemp2 * self.fRec73[1];
																																	let mut fTemp232: F32 = sl_hit(iSlow102, self.fConst9 * fTemp5 * F32::exp(0.057762265 * (if (self.fRec72[0] != 0.0) as i32 != 0 {48.0 * F32::max(0.0, F32::min(1.0, 0.020833334 * (self.fRec73[0] + 24.0) + self.fRec72[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7)) + -24.0} else {self.fRec73[0]} + fSlow104 * self.fRec9[0]))) * F32::max(0.0, F32::min(1.0, 2.5 * ((fTemp231 - fTemp6) / fTemp231)));
																																	self.fVec3[0] = fTemp232;
																																	self.fRec69[0] = 0.995 * self.fRec69[1] + fTemp232 - self.fVec3[1];
																																	*output1 = self.fRec69[0] * self.fRec68[0] * fTemp11 * fTemp27 * (1.0 - fTemp9 * if (self.fRec66[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec67[0] + self.fRec66[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec67[0]});
																																	self.fRec74[0] = fSlow107 * fTemp3 + self.fConst1 * fTemp2 * self.fRec74[1];
																																	self.fRec75[0] = fSlow108 * fTemp3 + self.fConst1 * fTemp2 * self.fRec75[1];
																																	self.fRec76[0] = fSlow109 * fTemp3 + self.fConst1 * fTemp2 * self.fRec76[1];
																																	self.fRec78[0] = fSlow110 * fTemp3 + self.fConst1 * fTemp2 * self.fRec78[1];
																																	self.fRec79[0] = fSlow111 * fTemp3 + self.fConst1 * fTemp2 * self.fRec79[1];
																																	let mut fTemp233: F32 = F32::max(0.005, 0.001 * if (self.fRec78[0] != 0.0) as i32 != 0 {1995.0 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.0005012531 * (self.fRec79[0] + -5.0)))) + self.fRec78[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 5.0} else {self.fRec79[0]});
																																	self.fRec80[0] = fSlow118 * fTemp3 + self.fConst1 * fTemp2 * self.fRec80[1];
																																	self.fRec81[0] = fSlow119 * fTemp3 + self.fConst1 * fTemp2 * self.fRec81[1];
																																	let mut fTemp234: F32 = sl_hit(iSlow115, self.fConst9 * fTemp5 * F32::exp(0.057762265 * (if (self.fRec80[0] != 0.0) as i32 != 0 {48.0 * F32::max(0.0, F32::min(1.0, 0.020833334 * (self.fRec81[0] + 24.0) + self.fRec80[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7)) + -24.0} else {self.fRec81[0]} + fSlow117 * self.fRec9[0]))) * F32::max(0.0, F32::min(1.0, 2.5 * ((fTemp233 - fTemp6) / fTemp233)));
																																	self.fVec4[0] = fTemp234;
																																	self.fRec77[0] = 0.995 * self.fRec77[1] + fTemp234 - self.fVec4[1];
																																	*output2 = self.fRec77[0] * self.fRec76[0] * fTemp11 * fTemp27 * (1.0 - fTemp9 * if (self.fRec74[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec75[0] + self.fRec74[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec75[0]});
																																	self.fRec82[0] = fSlow121 * fTemp3 + self.fConst1 * fTemp2 * self.fRec82[1];
																																	self.fRec83[0] = fSlow122 * fTemp3 + self.fConst1 * fTemp2 * self.fRec83[1];
																																	let mut fTemp235: F32 = if (self.fRec82[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec83[0] + self.fRec82[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec83[0]};
																																	self.fRec84[0] = fSlow124 * fTemp3 + self.fConst1 * fTemp2 * self.fRec84[1];
																																	self.fRec85[0] = fSlow125 * fTemp3 + self.fConst1 * fTemp2 * self.fRec85[1];
																																	let mut fTemp236: F32 = if (self.fRec84[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec85[0] + self.fRec84[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec85[0]};
																																	self.fRec86[0] = fSlow128 * fTemp3 + self.fConst1 * fTemp2 * self.fRec86[1];
																																	self.fRec87[0] = fSlow129 * fTemp3 + self.fConst1 * fTemp2 * self.fRec87[1];
																																	let mut fTemp237: F32 = if (self.fRec86[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec87[0] + self.fRec86[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec87[0]};
																																	let mut fTemp238: F32 = F32::max(0.0, F32::min(1.0, F32::max(0.0, F32::min(1.0, fTemp237 + fSlow127 * self.fRec9[0]))));
																																	let mut fTemp239: F32 = F32::powf(0.016, fTemp238);
																																	*output3 = fTemp11 * (self.fConst11 * (((fTemp6 < (0.005 * fTemp239)) as i32) as u32 as F32 * F32::sin(self.fConst10 * (fTemp5 / fTemp239)) * (2.7939678e-10 * fTemp174 * fTemp238 + 1.0) * (1.0 - F32::min(1.0, fTemp236 + fTemp235)) / fTemp239) + 0.05 * (self.fRec69[0] * fTemp236 * fSlow123 + self.fRec77[0] * fTemp235 * fSlow120));
																																	self.fRec88[0] = fSlow130 * fTemp3 + self.fConst1 * fTemp2 * self.fRec88[1];
																																	*output4 = self.fRec6[0] * self.fRec88[0] * fTemp11 * fTemp27;
																																	self.fRec89[0] = fSlow131 * fTemp3 + self.fConst1 * fTemp2 * self.fRec89[1];
																																	self.fRec90[0] = fSlow132 * fTemp3 + self.fConst1 * fTemp2 * self.fRec90[1];
																																	let mut fTemp240: F32 = F32::max(0.0, F32::min(1.0, if (self.fRec89[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec90[0] + self.fRec89[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec90[0]}));
																																	let mut fTemp241: F32 = 0.01 * fTemp240 + 0.006;
																																	let mut fTemp242: F32 = F32::floor(4.0 * fTemp240 + 0.5) * fTemp241;
																																	self.fRec91[0] = fSlow135 * fTemp3 + self.fConst1 * fTemp2 * self.fRec91[1];
																																	self.fRec92[0] = fSlow136 * fTemp3 + self.fConst1 * fTemp2 * self.fRec92[1];
																																	let mut fTemp243: F32 = if (self.fRec91[0] != 0.0) as i32 != 0 {3.98e+03 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.00025125628 * (self.fRec92[0] + -2e+01)))) + self.fRec91[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 2e+01} else {self.fRec92[0]};
																																	let mut fTemp244: F32 = F32::max(0.0001, 0.001 * fTemp243 * (fSlow134 * self.fRec9[0] + 1.0));
																																	let mut fTemp245: F32 = F32::max(0.0, fTemp6 - fTemp242);
																																	self.fRec93[0] = fSlow137 * fTemp3 + self.fConst1 * fTemp2 * self.fRec93[1];
																																	self.fRec94[0] = fSlow138 * fTemp3 + self.fConst1 * fTemp2 * self.fRec94[1];
																																	let mut fTemp246: F32 = F32::max(0.0, F32::min(1.0, if (self.fRec93[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec94[0] + self.fRec93[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec94[0]}));
																																	self.fRec95[0] = fSlow139 * fTemp3 + self.fConst1 * fTemp2 * self.fRec95[1];
																																	self.fRec96[0] = fSlow140 * fTemp3 + self.fConst1 * fTemp2 * self.fRec96[1];
																																	let mut fTemp247: F32 = if (self.fRec95[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec96[0] + self.fRec95[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec96[0]};
																																	let mut fTemp248: F32 = fSlow142 * self.fRec9[0] + 1.0;
																																	let mut fTemp249: F32 = 1.0 - fTemp246;
																																	self.fRec97[0] = fSlow143 * fTemp3 + self.fConst1 * fTemp2 * self.fRec97[1];
																																	self.fRec98[0] = fSlow144 * fTemp3 + self.fConst1 * fTemp2 * self.fRec98[1];
																																	let mut fTemp250: F32 = F32::max(1e-05, 0.001 * if (self.fRec97[0] != 0.0) as i32 != 0 {1e+01 * F32::max(0.0, F32::min(1.0, 0.1 * self.fRec98[0] + self.fRec97[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec98[0]});
																																	let mut fTemp251: F32 = self.fConst2 * (fTemp5 / fTemp241);
																																	let mut fTemp252: F32 = if (fTemp6 < fTemp242) as i32 != 0 {F32::exp(-2.5 * (fTemp251 - F32::floor(fTemp251)))} else {F32::min(1.0, fTemp245 / fTemp250) * (fTemp249 * F32::exp(-6.907755 * (fTemp245 / F32::max(0.0001, 0.001 * fTemp243 * fTemp248 * F32::powf(1e+01, -2.0 * fTemp247)))) + fTemp246 * F32::exp(-6.907755 * (fTemp245 / fTemp244)))};
																																	if iSlow23 != 0 {
																																		fTemp253 = self.fConst2 * fTemp23;
																																		fTemp254 = F32::max(0.0, fTemp253 - fTemp242);
																																		fTemp255 = self.fConst2 * (fTemp23 / fTemp241);
																																		self.fRec99[0] = if iTemp22 != 0 {if (fTemp253 < fTemp242) as i32 != 0 {F32::exp(-(2.5 * (fTemp255 - F32::floor(fTemp255))))} else {F32::min(1.0, fTemp254 / fTemp250) * (fTemp249 * F32::exp(-(6.907755 * (fTemp254 / F32::max(0.0001, 0.001 * fTemp243 * F32::powf(1e+01, -(2.0 * fTemp247)) * fTemp248)))) + fTemp246 * F32::exp(-(6.907755 * (fTemp254 / fTemp244))))}} else {self.fRec99[1]};
																																		fTemp256 = fSlow22 * self.fRec99[0];
																																	}
																																		let mut fTemp257: F32 = fTemp252 + fSlow22 * (fTemp256 - fTemp252);
																																		self.fRec100[0] = fSlow145 * fTemp3 + self.fConst1 * fTemp2 * self.fRec100[1];
																																		self.fRec101[0] = fSlow146 * fTemp3 + self.fConst1 * fTemp2 * self.fRec101[1];
																																		let mut fTemp258: F32 = 1.0 - fTemp9 * if (self.fRec100[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec101[0] + self.fRec100[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec101[0]};
																																		self.fRec102[0] = fSlow147 * fTemp3 + self.fConst1 * fTemp2 * self.fRec102[1];
																																		*output5 = self.fRec102[0] * fTemp11 * fTemp27 * fTemp258 * fTemp257;
																																		self.fRec103[0] = fSlow148 * fTemp3 + self.fConst1 * fTemp2 * self.fRec103[1];
																																		self.fRec104[0] = fSlow149 * fTemp3 + self.fConst1 * fTemp2 * self.fRec104[1];
																																		let mut fTemp259: F32 = if (self.fRec103[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec104[0] + self.fRec103[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec104[0]};
																																		let mut fTemp260: F32 = F32::max(0.0, F32::min(1.0, fTemp259));
																																		let mut fTemp261: F32 = 2.0 * fTemp260;
																																		let mut fTemp262: F32 = F32::max(0.0, 1.0 - F32::abs(fTemp261));
																																		self.fRec105[0] = fSlow150 * fTemp3 + self.fConst1 * fTemp2 * self.fRec105[1];
																																		self.fRec106[0] = fSlow151 * fTemp3 + self.fConst1 * fTemp2 * self.fRec106[1];
																																		self.fRec107[0] = fSlow152 * fTemp3 + self.fConst1 * fTemp2 * self.fRec107[1];
																																		self.fRec108[0] = fSlow153 * fTemp3 + self.fConst1 * fTemp2 * self.fRec108[1];
																																		*output6 = fTemp47 * F32::exp(0.057762265 * (if (self.fRec107[0] != 0.0) as i32 != 0 {48.0 * F32::max(0.0, F32::min(1.0, 0.020833334 * (self.fRec108[0] + 24.0) + self.fRec107[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7)) + -24.0} else {self.fRec108[0]} + 2.0 * self.fRec6[0] * if (self.fRec105[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec106[0] + self.fRec105[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec106[0]} * fTemp262 * F32::exp(-(self.fConst12 * fTemp5))));
																																		*output7 = fTemp259;
																																		self.fRec109[0] = fSlow154 * fTemp3 + self.fConst1 * fTemp2 * self.fRec109[1];
																																		self.fRec110[0] = fSlow155 * fTemp3 + self.fConst1 * fTemp2 * self.fRec110[1];
																																		self.fRec111[0] = fSlow158 * fTemp3 + self.fConst1 * fTemp2 * self.fRec111[1];
																																		self.fRec112[0] = fSlow159 * fTemp3 + self.fConst1 * fTemp2 * self.fRec112[1];
																																		*output8 = 0.001 * if (self.fRec111[0] != 0.0) as i32 != 0 {3.98e+03 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.00025125628 * (self.fRec112[0] + -2e+01)))) + self.fRec111[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 2e+01} else {self.fRec112[0]} * (fSlow157 * self.fRec9[0] + 1.0) * (fTemp29 * if (self.fRec109[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec110[0] + self.fRec109[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec110[0]} + 1.0);
																																		self.fRec113[0] = fSlow160 * fTemp3 + self.fConst1 * fTemp2 * self.fRec113[1];
																																		self.fRec114[0] = fSlow161 * fTemp3 + self.fConst1 * fTemp2 * self.fRec114[1];
																																		self.fRec115[0] = fSlow162 * fTemp3 + self.fConst1 * fTemp2 * self.fRec115[1];
																																		self.fRec116[0] = fSlow163 * fTemp3 + self.fConst1 * fTemp2 * self.fRec116[1];
																																		*output9 = F32::max(0.0, F32::min(1.0, F32::max(0.0, F32::min(1.0, 0.8 * fTemp237 + (0.5 - if (self.fRec115[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec116[0] + self.fRec115[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec116[0]}))) + 0.5 * self.fRec6[0] * if (self.fRec113[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec114[0] + self.fRec113[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec114[0]}));
																																		*output10 = F32::max(0.05, F32::min(0.95, 0.22 * F32::max(0.0, 1.0 - F32::abs(-2.0 * (1.0 - fTemp260))) + 0.3 * fTemp262 + 0.37 * F32::max(0.0, 1.0 - F32::abs(fTemp261 + -1.0)) + fSlow165 * self.fRec9[0]));
																																		*output11 = fSlow166;
																																		*output12 = fTemp47;
																																		self.fRec117[0] = fSlow167 * fTemp3 + self.fConst1 * fTemp2 * self.fRec117[1];
																																		self.fRec118[0] = fSlow168 * fTemp3 + self.fConst1 * fTemp2 * self.fRec118[1];
																																		self.fRec119[0] = fSlow171 * fTemp3 + self.fConst1 * fTemp2 * self.fRec119[1];
																																		self.fRec120[0] = fSlow172 * fTemp3 + self.fConst1 * fTemp2 * self.fRec120[1];
																																		*output13 = if (self.fRec119[0] != 0.0) as i32 != 0 {1.19e+04 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 8.4033614e-05 * (self.fRec120[0] + -1e+02)))) + self.fRec119[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 1e+02} else {self.fRec120[0]} * (fSlow170 * self.fRec9[0] + 1.0) * F32::exp(2.7725887 * if (self.fRec117[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec118[0] + self.fRec117[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec118[0]} * fTemp257);
																																		*output14 = fSlow173;
																																		self.fRec121[0] = fSlow174 * fTemp3 + self.fConst1 * fTemp2 * self.fRec121[1];
																																		self.fRec122[0] = fSlow175 * fTemp3 + self.fConst1 * fTemp2 * self.fRec122[1];
																																		*output15 = fSlow177 + self.fConst9 * fTemp5 * F32::exp(0.057762265 * if (self.fRec121[0] != 0.0) as i32 != 0 {48.0 * F32::max(0.0, F32::min(1.0, 0.020833334 * (self.fRec122[0] + 24.0) + self.fRec121[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7)) + -24.0} else {self.fRec122[0]});
																																		self.fRec123[0] = fSlow178 * fTemp3 + self.fConst1 * fTemp2 * self.fRec123[1];
																																		self.fRec124[0] = fSlow179 * fTemp3 + self.fConst1 * fTemp2 * self.fRec124[1];
																																		*output16 = if (self.fRec123[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec124[0] + self.fRec123[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec124[0]};
																																		self.fRec125[0] = fSlow180 * fTemp3 + self.fConst1 * fTemp2 * self.fRec125[1];
																																		self.fRec126[0] = fSlow181 * fTemp3 + self.fConst1 * fTemp2 * self.fRec126[1];
																																		*output17 = if (self.fRec125[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec126[0] + self.fRec125[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec126[0]};
																																		self.fRec127[0] = fSlow182 * fTemp3 + self.fConst1 * fTemp2 * self.fRec127[1];
																																		self.fRec128[0] = fSlow183 * fTemp3 + self.fConst1 * fTemp2 * self.fRec128[1];
																																		*output18 = if (self.fRec127[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec128[0] + self.fRec127[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec128[0]};
																																		self.fRec129[0] = fSlow184 * fTemp3 + self.fConst1 * fTemp2 * self.fRec129[1];
																																		self.fRec130[0] = fSlow185 * fTemp3 + self.fConst1 * fTemp2 * self.fRec130[1];
																																		*output19 = if (self.fRec129[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec130[0] + self.fRec129[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec130[0]};
																																		self.fRec131[0] = fSlow186 * fTemp3 + self.fConst1 * fTemp2 * self.fRec131[1];
																																		self.fRec132[0] = fSlow187 * fTemp3 + self.fConst1 * fTemp2 * self.fRec132[1];
																																		*output20 = if (self.fRec131[0] != 0.0) as i32 != 0 {7.98e+03 * VoiceDsp_faustpower4_f(F32::max(0.0, F32::min(1.0, F32::sqrt(F32::sqrt(F32::max(0.0, 0.00012531328 * (self.fRec132[0] + -2e+01)))) + self.fRec131[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))) + 2e+01} else {self.fRec132[0]};
																																		self.fRec133[0] = fSlow188 * fTemp3 + self.fConst1 * fTemp2 * self.fRec133[1];
																																		self.fRec134[0] = fSlow189 * fTemp3 + self.fConst1 * fTemp2 * self.fRec134[1];
																																		*output21 = self.fRec6[0] * if (self.fRec133[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec134[0] + self.fRec133[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec134[0]};
																																		self.fRec135[0] = fSlow190 * fTemp3 + self.fConst1 * fTemp2 * self.fRec135[1];
																																		self.fRec136[0] = fSlow191 * fTemp3 + self.fConst1 * fTemp2 * self.fRec136[1];
																																		*output22 = if (self.fRec135[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec136[0] + self.fRec135[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec136[0]};
																																		*output23 = fTemp11 * fTemp258 * fTemp257;
																																		*output24 = self.fRec102[0] * fTemp27;
																																		self.fRec137[0] = fSlow192 * fTemp3 + self.fConst1 * fTemp2 * self.fRec137[1];
																																		self.fRec138[0] = fSlow193 * fTemp3 + self.fConst1 * fTemp2 * self.fRec138[1];
																																		*output25 = fSlow195 * if (self.fRec137[0] != 0.0) as i32 != 0 {2.0 * F32::max(0.0, F32::min(1.0, 0.5 * (self.fRec138[0] + 1.0) + self.fRec137[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7)) + -1.0} else {self.fRec138[0]};
																																		*output26 = (iSlow194) as F32;
																																		*output27 = fSlow196;
																																		*output28 = fTemp6;
																																		self.fRec139[0] = fSlow197 * fTemp3 + self.fConst1 * fTemp2 * self.fRec139[1];
																																		self.fRec140[0] = fSlow198 * fTemp3 + self.fConst1 * fTemp2 * self.fRec140[1];
																																		*output29 = if (self.fRec139[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec140[0] + self.fRec139[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec140[0]};
																																		self.fRec141[0] = fSlow199 * fTemp3 + self.fConst1 * fTemp2 * self.fRec141[1];
																																		self.fRec142[0] = fSlow200 * fTemp3 + self.fConst1 * fTemp2 * self.fRec142[1];
																																		*output30 = if (self.fRec141[0] != 0.0) as i32 != 0 {F32::max(0.0, F32::min(1.0, self.fRec142[0] + self.fRec141[0] * fTemp11 * fTemp10 * fTemp8 * fTemp7))} else {self.fRec142[0]};
																																		self.fVec0[1] = self.fVec0[0];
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
																																		self.fRec13[1] = self.fRec13[0];
																																		self.fRec14[1] = self.fRec14[0];
																																		self.fRec15[1] = self.fRec15[0];
																																		if iSlow23 != 0 {
																																			self.fRec16[1] = self.fRec16[0];
																																		}
																																			self.fRec17[1] = self.fRec17[0];
																																			self.fRec18[1] = self.fRec18[0];
																																			self.fRec19[1] = self.fRec19[0];
																																			self.fRec20[1] = self.fRec20[0];
																																			self.fRec21[1] = self.fRec21[0];
																																			self.fRec22[1] = self.fRec22[0];
																																			self.fRec24[1] = self.fRec24[0];
																																			self.fRec25[1] = self.fRec25[0];
																																			self.fRec26[1] = self.fRec26[0];
																																			self.fRec27[1] = self.fRec27[0];
																																			self.fRec28[1] = self.fRec28[0];
																																			self.fRec29[1] = self.fRec29[0];
																																			self.fRec30[1] = self.fRec30[0];
																																			self.fRec31[1] = self.fRec31[0];
																																			self.fRec32[1] = self.fRec32[0];
																																			self.fRec33[1] = self.fRec33[0];
																																			self.fRec34[1] = self.fRec34[0];
																																			self.fRec35[1] = self.fRec35[0];
																																			self.fRec36[1] = self.fRec36[0];
																																			self.fRec37[1] = self.fRec37[0];
																																			if iSlow23 != 0 {
																																				self.fRec38[1] = self.fRec38[0];
																																			}
																																				self.fRec39[1] = self.fRec39[0];
																																				self.fRec40[1] = self.fRec40[0];
																																				if iSlow23 != 0 {
																																					self.fRec41[1] = self.fRec41[0];
																																				}
																																					self.fRec23[1] = self.fRec23[0];
																																					self.fRec42[1] = self.fRec42[0];
																																					if (iSlow40 & (iSlow77 & iSlow85)) | ((iSlow40 & (iSlow77 & iSlow83)) | ((iSlow40 & (iSlow77 & iSlow81)) | (iSlow40 & (iSlow77 & iSlow79)))) != 0 {
																																						self.fVec1[1] = self.fVec1[0];
																																					}
																																						if (iSlow40 & (iSlow77 & iSlow81)) | (iSlow40 & (iSlow77 & iSlow79)) != 0 {
																																							self.fRec43[1] = self.fRec43[0];
																																							self.fRec44[1] = self.fRec44[0];
																																						}
																																							if (iSlow40 & (iSlow77 & iSlow85)) | ((iSlow40 & (iSlow77 & iSlow83)) | ((iSlow40 & (iSlow77 & iSlow81)) | ((iSlow40 & (iSlow77 & iSlow79)) | (iSlow40 & (iSlow77 & iSlow89))))) != 0 {
																																								self.fRec45[1] = self.fRec45[0];
																																								self.fRec46[1] = self.fRec46[0];
																																								self.fRec47[1] = self.fRec47[0];
																																								self.fRec48[1] = self.fRec48[0];
																																							}
																																								if iSlow40 & (iSlow77 & iSlow89) != 0 {
																																									self.fRec50[1] = self.fRec50[0];
																																									self.fRec51[1] = self.fRec51[0];
																																								}
																																									if (iSlow40 & (iSlow77 & iSlow85)) | ((iSlow40 & (iSlow77 & iSlow83)) | (iSlow40 & (iSlow77 & iSlow89))) != 0 {
																																										self.fRec52[1] = self.fRec52[0];
																																										self.fVec2[1] = self.fVec2[0];
																																									}
																																										if iSlow40 & (iSlow77 & iSlow89) != 0 {
																																											self.fRec49[1] = self.fRec49[0];
																																										}
																																											if (iSlow40 & (iSlow77 & iSlow85)) | (iSlow40 & (iSlow77 & iSlow83)) != 0 {
																																												self.fRec53[1] = self.fRec53[0];
																																												self.fRec54[1] = self.fRec54[0];
																																											}
																																												if iSlow40 & (iSlow77 & iSlow85) != 0 {
																																													self.fRec55[1] = self.fRec55[0];
																																													self.fRec56[1] = self.fRec56[0];
																																												}
																																													self.iRec58[1] = self.iRec58[0];
																																													if iSlow40 != 0 {
																																														for j0 in (1..=3).rev() {
																																															self.fRec57[j0 as usize] = self.fRec57[(i32::wrapping_sub(j0, 1)) as usize];
																																														}
																																														self.fRec59[1] = self.fRec59[0];
																																														self.fRec60[1] = self.fRec60[0];
																																													}
																																														if iSlow40 & iSlow29 != 0 {
																																															self.fRec64[1] = self.fRec64[0];
																																															self.fRec65[1] = self.fRec65[0];
																																															self.fRec61[1] = self.fRec61[0];
																																															self.fRec62[1] = self.fRec62[0];
																																														}
																																															self.fRec66[1] = self.fRec66[0];
																																															self.fRec67[1] = self.fRec67[0];
																																															self.fRec68[1] = self.fRec68[0];
																																															self.fRec70[1] = self.fRec70[0];
																																															self.fRec71[1] = self.fRec71[0];
																																															self.fRec72[1] = self.fRec72[0];
																																															self.fRec73[1] = self.fRec73[0];
																																															self.fVec3[1] = self.fVec3[0];
																																															self.fRec69[1] = self.fRec69[0];
																																															self.fRec74[1] = self.fRec74[0];
																																															self.fRec75[1] = self.fRec75[0];
																																															self.fRec76[1] = self.fRec76[0];
																																															self.fRec78[1] = self.fRec78[0];
																																															self.fRec79[1] = self.fRec79[0];
																																															self.fRec80[1] = self.fRec80[0];
																																															self.fRec81[1] = self.fRec81[0];
																																															self.fVec4[1] = self.fVec4[0];
																																															self.fRec77[1] = self.fRec77[0];
																																															self.fRec82[1] = self.fRec82[0];
																																															self.fRec83[1] = self.fRec83[0];
																																															self.fRec84[1] = self.fRec84[0];
																																															self.fRec85[1] = self.fRec85[0];
																																															self.fRec86[1] = self.fRec86[0];
																																															self.fRec87[1] = self.fRec87[0];
																																															self.fRec88[1] = self.fRec88[0];
																																															self.fRec89[1] = self.fRec89[0];
																																															self.fRec90[1] = self.fRec90[0];
																																															self.fRec91[1] = self.fRec91[0];
																																															self.fRec92[1] = self.fRec92[0];
																																															self.fRec93[1] = self.fRec93[0];
																																															self.fRec94[1] = self.fRec94[0];
																																															self.fRec95[1] = self.fRec95[0];
																																															self.fRec96[1] = self.fRec96[0];
																																															self.fRec97[1] = self.fRec97[0];
																																															self.fRec98[1] = self.fRec98[0];
																																															if iSlow23 != 0 {
																																																self.fRec99[1] = self.fRec99[0];
																																															}
																																																self.fRec100[1] = self.fRec100[0];
																																																self.fRec101[1] = self.fRec101[0];
																																																self.fRec102[1] = self.fRec102[0];
																																																self.fRec103[1] = self.fRec103[0];
																																																self.fRec104[1] = self.fRec104[0];
																																																self.fRec105[1] = self.fRec105[0];
																																																self.fRec106[1] = self.fRec106[0];
																																																self.fRec107[1] = self.fRec107[0];
																																																self.fRec108[1] = self.fRec108[0];
																																																self.fRec109[1] = self.fRec109[0];
																																																self.fRec110[1] = self.fRec110[0];
																																																self.fRec111[1] = self.fRec111[0];
																																																self.fRec112[1] = self.fRec112[0];
																																																self.fRec113[1] = self.fRec113[0];
																																																self.fRec114[1] = self.fRec114[0];
																																																self.fRec115[1] = self.fRec115[0];
																																																self.fRec116[1] = self.fRec116[0];
																																																self.fRec117[1] = self.fRec117[0];
																																																self.fRec118[1] = self.fRec118[0];
																																																self.fRec119[1] = self.fRec119[0];
																																																self.fRec120[1] = self.fRec120[0];
																																																self.fRec121[1] = self.fRec121[0];
																																																self.fRec122[1] = self.fRec122[0];
																																																self.fRec123[1] = self.fRec123[0];
																																																self.fRec124[1] = self.fRec124[0];
																																																self.fRec125[1] = self.fRec125[0];
																																																self.fRec126[1] = self.fRec126[0];
																																																self.fRec127[1] = self.fRec127[0];
																																																self.fRec128[1] = self.fRec128[0];
																																																self.fRec129[1] = self.fRec129[0];
																																																self.fRec130[1] = self.fRec130[0];
																																																self.fRec131[1] = self.fRec131[0];
																																																self.fRec132[1] = self.fRec132[0];
																																																self.fRec133[1] = self.fRec133[0];
																																																self.fRec134[1] = self.fRec134[0];
																																																self.fRec135[1] = self.fRec135[0];
																																																self.fRec136[1] = self.fRec136[0];
																																																self.fRec137[1] = self.fRec137[0];
																																																self.fRec138[1] = self.fRec138[0];
																																																self.fRec139[1] = self.fRec139[0];
																																																self.fRec140[1] = self.fRec140[0];
																																																self.fRec141[1] = self.fRec141[0];
																																																self.fRec142[1] = self.fRec142[0];
																																															}
																																															self.iTempPerm0 = iTemp22;
																																															self.fTempPerm1 = fTemp23;
																																															self.fTempPerm2 = fTemp24;
																																															self.fTempPerm3 = fTemp25;
																																															self.fTempPerm4 = fTemp45;
																																															self.fTempPerm5 = fTemp53;
																																															self.fTempPerm6 = fTemp56;
																																															self.fTempPerm7 = fTemp65;
																																															self.fTempPerm8 = fTemp66;
																																															self.fTempPerm9 = fTemp67;
																																															self.fTempPerm10 = fTemp68;
																																															self.fTempPerm11 = fTemp69;
																																															self.fTempPerm12 = fTemp70;
																																															self.fTempPerm13 = fTemp71;
																																															self.fTempPerm14 = fTemp72;
																																															self.fTempPerm15 = fTemp73;
																																															self.fTempPerm16 = fTemp74;
																																															self.fTempPerm17 = fTemp75;
																																															self.fTempPerm18 = fTemp76;
																																															self.fTempPerm19 = fTemp77;
																																															self.fTempPerm20 = fTemp78;
																																															self.fTempPerm21 = fTemp79;
																																															self.fTempPerm22 = fTemp80;
																																															self.fTempPerm23 = fTemp81;
																																															self.fTempPerm24 = fTemp82;
																																															self.fTempPerm25 = fTemp83;
																																															self.fTempPerm26 = fTemp84;
																																															self.fTempPerm27 = fTemp85;
																																															self.fTempPerm28 = fTemp86;
																																															self.fTempPerm29 = fTemp87;
																																															self.fTempPerm30 = fTemp88;
																																															self.fTempPerm31 = fTemp89;
																																															self.fTempPerm32 = fTemp90;
																																															self.fTempPerm33 = fTemp91;
																																															self.fTempPerm34 = fTemp92;
																																															self.fTempPerm35 = fTemp93;
																																															self.fTempPerm36 = fTemp94;
																																															self.fTempPerm37 = fTemp95;
																																															self.fTempPerm38 = fTemp96;
																																															self.fTempPerm39 = fTemp97;
																																															self.fTempPerm40 = fTemp98;
																																															self.fTempPerm41 = fTemp99;
																																															self.fTempPerm42 = fTemp100;
																																															self.fTempPerm43 = fTemp101;
																																															self.fTempPerm44 = fTemp102;
																																															self.fTempPerm45 = fTemp103;
																																															self.fTempPerm46 = fTemp104;
																																															self.fTempPerm47 = fTemp105;
																																															self.fTempPerm48 = fTemp106;
																																															self.fTempPerm49 = fTemp107;
																																															self.fTempPerm50 = fTemp108;
																																															self.fTempPerm51 = fTemp109;
																																															self.fTempPerm52 = fTemp110;
																																															self.fTempPerm53 = fTemp111;
																																															self.fTempPerm54 = fTemp112;
																																															self.fTempPerm55 = fTemp113;
																																															self.fTempPerm56 = fTemp114;
																																															self.fTempPerm57 = fTemp115;
																																															self.fTempPerm58 = fTemp116;
																																															self.fTempPerm59 = fTemp117;
																																															self.fTempPerm60 = fTemp118;
																																															self.fTempPerm61 = fTemp119;
																																															self.fTempPerm62 = fTemp120;
																																															self.fTempPerm63 = fTemp121;
																																															self.fTempPerm64 = fTemp122;
																																															self.fTempPerm65 = fTemp123;
																																															self.fTempPerm66 = fTemp124;
																																															self.fTempPerm67 = fTemp125;
																																															self.fTempPerm68 = fTemp126;
																																															self.fTempPerm69 = fTemp127;
																																															self.fTempPerm70 = fTemp128;
																																															self.fTempPerm71 = fTemp129;
																																															self.fTempPerm72 = fTemp130;
																																															self.fTempPerm73 = fTemp131;
																																															self.fTempPerm74 = fTemp132;
																																															self.fTempPerm75 = fTemp133;
																																															self.fTempPerm76 = fTemp134;
																																															self.fTempPerm77 = fTemp135;
																																															self.fTempPerm78 = fTemp136;
																																															self.fTempPerm79 = fTemp137;
																																															self.fTempPerm80 = fTemp138;
																																															self.fTempPerm81 = fTemp139;
																																															self.fTempPerm82 = fTemp140;
																																															self.fTempPerm83 = fTemp141;
																																															self.fTempPerm84 = fTemp142;
																																															self.fTempPerm85 = fTemp143;
																																															self.fTempPerm86 = fTemp144;
																																															self.fTempPerm87 = fTemp145;
																																															self.fTempPerm88 = fTemp146;
																																															self.fTempPerm89 = fTemp147;
																																															self.fTempPerm90 = fTemp148;
																																															self.fTempPerm91 = fTemp149;
																																															self.fTempPerm92 = fTemp150;
																																															self.fTempPerm93 = fTemp151;
																																															self.fTempPerm94 = fTemp152;
																																															self.fTempPerm95 = fTemp153;
																																															self.fTempPerm96 = fTemp154;
																																															self.fTempPerm97 = fTemp155;
																																															self.fTempPerm98 = fTemp156;
																																															self.fTempPerm99 = fTemp157;
																																															self.fTempPerm100 = fTemp158;
																																															self.fTempPerm101 = fTemp159;
																																															self.fTempPerm102 = fTemp160;
																																															self.fTempPerm103 = fTemp161;
																																															self.fTempPerm104 = fTemp162;
																																															self.fTempPerm105 = fTemp163;
																																															self.fTempPerm106 = fTemp164;
																																															self.iTempPerm107 = iTemp165;
																																															self.fTempPerm108 = fTemp166;
																																															self.fTempPerm109 = fTemp167;
																																															self.fTempPerm110 = fTemp168;
																																															self.fTempPerm111 = fTemp169;
																																															self.fTempPerm112 = fTemp170;
																																															self.fTempPerm113 = fTemp171;
																																															self.fTempPerm114 = fTemp172;
																																															self.fTempPerm115 = fTemp173;
																																															self.fTempPerm116 = fTemp175;
																																															self.fTempPerm117 = fTemp176;
																																															self.fTempPerm118 = fTemp177;
																																															self.fTempPerm119 = fTemp178;
																																															self.fTempPerm120 = fTemp179;
																																															self.fTempPerm121 = fTemp180;
																																															self.fTempPerm122 = fTemp181;
																																															self.fTempPerm123 = fTemp182;
																																															self.fTempPerm124 = fTemp183;
																																															self.fTempPerm125 = fTemp184;
																																															self.fTempPerm126 = fTemp185;
																																															self.fTempPerm127 = fTemp186;
																																															self.fTempPerm128 = fTemp187;
																																															self.fTempPerm129 = fTemp188;
																																															self.fTempPerm130 = fTemp189;
																																															self.fTempPerm131 = fTemp190;
																																															self.fTempPerm132 = fTemp191;
																																															self.fTempPerm133 = fTemp192;
																																															self.fTempPerm134 = fTemp193;
																																															self.fTempPerm135 = fTemp194;
																																															self.fTempPerm136 = fTemp195;
																																															self.fTempPerm137 = fTemp196;
																																															self.fTempPerm138 = fTemp197;
																																															self.fTempPerm139 = fTemp198;
																																															self.fTempPerm140 = fTemp199;
																																															self.fTempPerm141 = fTemp200;
																																															self.fTempPerm142 = fTemp201;
																																															self.fTempPerm143 = fTemp202;
																																															self.fTempPerm144 = fTemp203;
																																															self.fTempPerm145 = fTemp204;
																																															self.fTempPerm146 = fTemp205;
																																															self.fTempPerm147 = fTemp206;
																																															self.fTempPerm148 = fTemp207;
																																															self.fTempPerm149 = fTemp208;
																																															self.fTempPerm150 = fTemp209;
																																															self.fTempPerm151 = fTemp210;
																																															self.fTempPerm152 = fTemp211;
																																															self.fTempPerm153 = fTemp212;
																																															self.fTempPerm154 = fTemp213;
																																															self.fTempPerm155 = fTemp214;
																																															self.fTempPerm156 = fTemp215;
																																															self.fTempPerm157 = fTemp216;
																																															self.fTempPerm158 = fTemp217;
																																															self.fTempPerm159 = fTemp218;
																																															self.fTempPerm160 = fTemp219;
																																															self.fTempPerm161 = fTemp220;
																																															self.fTempPerm162 = fTemp221;
																																															self.fTempPerm163 = fTemp222;
																																															self.fTempPerm164 = fTemp223;
																																															self.fTempPerm165 = fTemp224;
																																															self.fTempPerm166 = fTemp225;
																																															self.fTempPerm167 = fTemp226;
																																															self.fTempPerm168 = fTemp227;
																																															self.fTempPerm169 = fTemp228;
																																															self.fTempPerm170 = fTemp229;
																																															self.fTempPerm171 = fTemp230;
																																															self.fTempPerm172 = fTemp253;
																																															self.fTempPerm173 = fTemp254;
																																															self.fTempPerm174 = fTemp255;
																																															self.fTempPerm175 = fTemp256;
																																														}

}

