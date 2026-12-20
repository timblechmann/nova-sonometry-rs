use nova_sonometry::perceptual::Slaney;
use nova_sonometry::phase::Radians;
use nova_sonometry::{
    Amplitude, Bark, Cents, Decibel, Erb, Frequency, Mel, MidiNote, Octave, Phase, PhaseIncrement,
    Power, Semitones,
};

fn main() {
    // Level & decibels
    let amp = Amplitude::new(0.5_f32);
    let db: Decibel<f32> = amp.to_decibel();
    let power: Power<f32> = amp.to_power();
    let silence_db = Amplitude::<f32>::zero().to_decibel();
    println!(
        "amp={:.2} -> {:.4} dB, power={:.2} ({:.4} dB), silence={}",
        amp.get(),
        db.get(),
        power.get(),
        power.to_decibel().get(),
        silence_db.get()
    );

    // Pitch, frequency & mixed intervals
    let sr = Frequency::hertz(48_000.0_f64);
    let a4 = MidiNote::new(69.0);
    let a5 = Frequency::hertz(880.0);
    let interval: Semitones<f64> = a5 - a4;
    let detuned = Frequency::hertz(440.0) + Cents::new(50.0);
    let up_octave = a4 + Octave::new(1.0);
    let cps = a5.to_cycles_per_sample(sr);
    let rad = a5.to_radians_per_sample(sr);
    println!(
        "A5 - A4 = {:.1} st, A4+50c = {:.2} Hz, A4+1oct = MIDI {:.1}",
        interval.get(),
        detuned.get(),
        up_octave.get()
    );
    println!(
        "A5 @ 48 kHz = {:.6} cyc/sample = {:.6} rad/sample",
        cps.get(),
        rad.get()
    );

    // Perceptual scales
    let mel_htk: Mel<f64> = Mel::from_frequency(a5);
    let mel_slaney: Mel<f64, Slaney> = Mel::from_frequency(a5);
    let bark = Bark::from_frequency(a5);
    let erb = Erb::from_frequency(a5);
    println!(
        "880 Hz -> mel(HTK)={:.2}, mel(Slaney)={:.2}, bark={:.2}, erb={:.2}",
        mel_htk.get(),
        mel_slaney.get(),
        bark.get(),
        erb.get()
    );

    // Phase accumulator (division-free fast path)
    let mut phase = Phase::<f64, Radians>::zero();
    let inc = PhaseIncrement::from_frequency_inv_sr(Frequency::hertz(12_000.0), 1.0 / sr.get());
    for step in 0..4 {
        phase.advance(inc);
        println!("phase[{step}] = {:.4} rad", phase.get());
    }
}
