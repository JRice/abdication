// plugin-fx.dsp — ABDrum's effects, run once per pad on the sum of its
// overlapping hits. The plugin drives `tune` (Tone's pitch, keytracked to the
// latest note when Keytrack is on), `hit` (a pulse on every note-on) and
// `vel` (its velocity), and passes on the voice's Envelope settings, so the
// effects' sends (their rings) follow the same envelope, restarted by every hit.
//
//   Crush -> [Filter, Pre] -> Drive -> Ring mod -> Comb -> [Filter, Post]
//         -> Compressor -> Chop

declare name "ABDrumFX";
import("stdfaust.lib");
fx = library("fx.lib");
md = library("mod.lib");

// Control smoothing that snaps to its target on a hit, as the voice's does:
// a choke clears the effects (their smoothers with them), and the next hit
// mustn't glide in from zero (an open filter closing, a drive fading up).
smooth = si.smooth((1 - 44.1 / ma.SR) * (1 - hit));
tune = hslider("tune", 50, 1, 20000, 0.01);
hit  = button("hit") <: _ > _';
vel  = hslider("vel", 1, 0, 1, 0.001);

modEnv = md.envelope(hslider("env_attack", 0, 0, 1000, 0.1) / 1000 : smooth, hslider("env_decay", 300, 5, 4000, 0.1) / 1000 : smooth,
                     hslider("env_curve", 0.5, 0, 1, 0.001) : smooth, hslider("env_velocity", 0.5, 0, 1, 0.001) : smooth, vel, hit);
// Each control below takes a send ("Mod": its ring), -1..1 of its travel.

cr(x) = hgroup("[6]Crush", x);
crAmount = cr(hslider("[0]Amount [tooltip:Lowers the sample rate (to 2 kHz), then the bit depth (to 4)]", 0, 0, 1, 0.001)) : smooth
         : md.lin(0, 1, (cr(hslider("[0]Amount Mod", 0, -1, 1, 0.001)) : smooth), modEnv);

dv(x) = hgroup("[7]Drive", x);
dvType   = dv(nentry("[0]Type [style:menu{'Tape':0;'Tube':1;'Clip':2;'Fuzz':3}]", 0, 0, 3, 1));
dvAmount = dv(hslider("[1]Amount [tooltip:First third: blends the drive under the clean hit. Above: all drive, harder]", 0, 0, 1, 0.001)) : smooth
         : md.lin(0, 1, (dv(hslider("[1]Amount Mod", 0, -1, 1, 0.001)) : smooth), modEnv);

rmg(x) = hgroup("[8]Ring Mod", x);
rmAmount = rmg(hslider("[0]Amount [tooltip:Deepens the ring mod as its carrier climbs from 1.07x to 3.7x Tone's pitch]", 0, 0, 1, 0.001)) : smooth
         : md.lin(0, 1, (rmg(hslider("[0]Amount Mod", 0, -1, 1, 0.001)) : smooth), modEnv);

cb(x) = hgroup("[9]Comb", x);
cbAmount = cb(hslider("[0]Amount [tooltip:Feedback (ring length) and mix together. Tuned to Tone's pitch, inharmonic]", 0, 0, 1, 0.001)) : smooth
         : md.lin(0, 1, (cb(hslider("[0]Amount Mod", 0, -1, 1, 0.001)) : smooth), modEnv);

ft(x) = hgroup("[11]Filter", x);
ftCutoff = ft(hslider("[0]Cutoff [unit:Hz] [scale:log] [tooltip:The SH-101's filter (lowpass, or bandpass/highpass by Type). At the top (20 kHz) it's off]", 20000, 20, 20000, 0.1)) : smooth
         : md.skew(20, 20000, (ft(hslider("[0]Cutoff Mod", 0, -1, 1, 0.001)) : smooth), modEnv);
ftResonance = ft(hslider("[1]Resonance [tooltip:Up to the edge of oscillation: the top rings for about 2 s, then dies away]", 0, 0, 1, 0.001)) : smooth
            : md.lin(0, 1, (ft(hslider("[1]Resonance Mod", 0, -1, 1, 0.001)) : smooth), modEnv);
// Post: after Comb, as it always was. Pre: before Drive, so its resonance is
// driven (a pinged peak squared off into a buzzing zap). The filter not in
// use gets the bypass cutoff, which skips its code.
ftPosition = ft(nentry("[2]Position [style:menu{'Post (after Comb)':0;'Pre (into Drive)':1}]", 0, 0, 1, 1));
ftPre  = ftPosition > 0.5;
// Type (Nov 2026): the SH-101's lowpass, or the same filter read out as a
// bandpass or highpass.
ftType = ft(nentry("[3]Type [style:menu{'LP (24 dB)':0;'BP (12 dB each side)':1;'HP (24 dB)':2;'Gap (HP into LP)':3}]", 0, 0, 3, 1));
// Gap (Nov 2026, after the Machinedrum's track filter): its lowpass sits
// Width x 6 octaves above the highpass at the cutoff (fx.lib padFilter).
ftWidth = ft(hslider("[4]Width [tooltip:Gap only: how far above the cutoff the lowpass sits, 0 to 6 octaves]", 0.33, 0, 1, 0.001)) : smooth
        : md.lin(0, 1, (ft(hslider("[4]Width Mod", 0, -1, 1, 0.001)) : smooth), modEnv);
ftAt(here) = select2(here, 20000, ftCutoff);

cp(x) = hgroup("[10]Compressor", x);
cpThreshold = cp(hslider("[0]Threshold [unit:dB] [tooltip:0 dB is off. 4:1, hard knee, auto makeup]", 0, -40, 0, 0.1)) : smooth
            : md.lin(-40, 0, (cp(hslider("[0]Threshold Mod", 0, -1, 1, 0.001)) : smooth), modEnv);
cpTiming    = cp(nentry("[1]Timing [style:menu{'Squash 0.3/50 ms':0;'Tight 1/80 ms':1;'Punch 3/120 ms':2;'Snap 10/200 ms':3;'Open 30/400 ms':4}]", 2, 0, 4, 1));

ch(x) = hgroup("[12]Chop", x);
chHold = ch(hslider("[0]Hold [unit:ms] [scale:log] [tooltip:Each hit, then the gate slams shut. At the top (2 s) it's off]", 2000, 5, 2000, 0.1)) : smooth
       : md.skew(5, 2000, (ch(hslider("[0]Hold Mod", 0, -1, 1, 0.001)) : smooth), modEnv);
chRate = ch(hslider("[1]Rate [tooltip:Square-wave AM from each hit: its first fifth deepens it at 10 Hz, then 10 to 400 Hz]", 0, 0, 1, 0.001)) : smooth
       : md.lin(0, 1, (ch(hslider("[1]Rate Mod", 0, -1, 1, 0.001)) : smooth), modEnv);

process = fx.crush(crAmount) : fx.padFilter(ftAt(ftPre), ftResonance, ftType, ftWidth) : fx.drive(dvType, dvAmount)
        : fx.ringMod(rmAmount, tune, hit) : fx.comb(cbAmount, tune) : fx.padFilter(ftAt(1 - ftPre), ftResonance, ftType, ftWidth)
        : fx.compressor(cpThreshold, cpTiming) : fx.chop(chHold, chRate, hit);
