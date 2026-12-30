// The sound that plays when a solver finishes a puzzle, made in code from simple tones and noise.
//
// It sounds like someone solving an anagram. Soft mallets play a tune's six notes quickly and out
// of order, and then again with half of them in place. Then the tune plays as it should, and its
// last note rings out over a warm chord.
//
// Most of the numbers below simply set how that sounds. People picked this version by ear, out of
// many.

// Every device makes the sound at this many samples per second. The room's echo has one random
// number per sample, so another rate would change the echo.
const SAMPLE_RATE = 48000;

const SOUND_SECONDS = 3.7;
const BEAT_SECONDS = 0.44;

// The tune, with the beat that each note starts on and how many beats it lasts. The last note rings
// until the sound ends.
const TUNE = [
    { note: "E4", startBeat: 0, beatCount: 0.5 },
    { note: "G#4", startBeat: 0.5, beatCount: 0.5 },
    { note: "F#4", startBeat: 1, beatCount: 0.5 },
    { note: "C#5", startBeat: 1.5, beatCount: 1 },
    { note: "B4", startBeat: 2.5, beatCount: 0.5 },
    { note: "E5", startBeat: 3 },
];

// The low notes that go with the tune, before its last note.
const LOW_NOTES = [
    { note: "E3", startBeat: 0, beatCount: 1 },
    { note: "A3", startBeat: 1.5, beatCount: 0.95 },
    { note: "B3", startBeat: 2.5, beatCount: 0.5 },
];

// The two attempts at putting the tune's notes in order, as positions in `TUNE`. The second attempt
// is slower than the first, and its notes are louder and ring longer.
const ATTEMPTS = [
    { order: [3, 5, 1, 4, 0, 2], beatsPerNote: 0.17, force: 0.255, resonance: 0.25 },
    { order: [0, 3, 2, 5, 4, 1], beatsPerNote: 0.2, force: 0.374, resonance: 0.45 },
];

// A sound that fades to this share of its volume counts as silent.
const SILENT_SHARE = 0.001;

const NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

// Returns a note's frequency in hertz, such as 440 for "A4".
function frequencyOf(note) {
    const octave = Number(note.at(-1));
    const semitonesAboveC = NOTE_NAMES.indexOf(note.slice(0, -1));
    const semitonesAboveA4 = 12 * (octave - 4) + semitonesAboveC - NOTE_NAMES.indexOf("A");
    return 440 * 2 ** (semitonesAboveA4 / 12);
}

// Returns a function that picks a random number between two others, by the method known as
// mulberry32. The same seed always leads to the same numbers, so the sound never varies.
function createRandom(seed) {
    let state = seed;
    return (low, high) => {
        state = (state + 0x6d2b79f5) >>> 0;
        let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
        mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
        const share = ((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32;
        return low + (high - low) * share;
    };
}

// Makes the echo of a small room: a few separate reflections, and a tail that fades and grows
// duller.
function createRoomEcho(context, random) {
    const seconds = 1.5;
    const length = SAMPLE_RATE * seconds;
    const echo = context.createBuffer(2, length, SAMPLE_RATE);
    for (const channel of [0, 1]) {
        const samples = echo.getChannelData(channel);
        let smoothed = 0;
        for (let i = 0; i < length; i++) {
            const time = i / SAMPLE_RATE;
            // The room soaks up tones above this frequency.
            const cutoff = 3400 * (0.25 + 0.75 * Math.exp((-3 * time) / seconds));
            const smoothing = 1 - Math.exp((-2 * Math.PI * cutoff) / SAMPLE_RATE);
            smoothed += smoothing * (random(-1, 1) - smoothed);
            const buildUp = Math.min(1, time / 0.02);
            samples[i] = smoothed * buildUp * SILENT_SHARE ** (time / seconds);
        }
        for (let reflection = 0; reflection < 6; reflection++) {
            const position = Math.floor(SAMPLE_RATE * random(0.008, 0.055));
            samples[position] += random(-0.5, 0.5);
        }
    }
    return echo;
}

// Makes two seconds of hiss. Each tap of a mallet uses a short piece of it.
function createHiss(context, random) {
    const hiss = context.createBuffer(1, 2 * SAMPLE_RATE, SAMPLE_RATE);
    const samples = hiss.getChannelData(0);
    for (let i = 0; i < samples.length; i++) {
        samples[i] = random(-1, 1);
    }
    return hiss;
}

// Creates what the instruments play through: the echo of a small room, and a volume that fades to
// silence at the end of the sound. Returns the node that the instruments connect to.
function createOutput(context, start, random) {
    const input = new GainNode(context);

    // Brings the sound's overall loudness to -22.7 LUFS, the unit that broadcasters use. After a
    // change to the notes, a tool such as `ffmpeg` can measure the new loudness.
    const volume = 1.189;
    const fadeSeconds = 1.2;
    const fadeCurve = Float32Array.from(
        { length: 64 },
        (_, i) => volume * Math.cos((i / 63) * (Math.PI / 2)) ** 2,
    );
    const fader = new GainNode(context, { gain: volume });
    fader.gain.setValueCurveAtTime(fadeCurve, start + SOUND_SECONDS - fadeSeconds, fadeSeconds);
    fader.connect(context.destination);
    input.connect(fader);

    // Low notes would make the echo muddy, so they stay out of it.
    const echoInput = new BiquadFilterNode(context, { type: "highpass", frequency: 220, Q: 0.5 });
    const echo = new ConvolverNode(context, { buffer: createRoomEcho(context, random) });
    const echoVolume = new GainNode(context, { gain: 0.28 });
    input.connect(echoInput).connect(echo).connect(echoVolume).connect(fader);
    return input;
}

// The mallets and strings that play the sound.
class Instruments {
    constructor(context, output, random) {
        this.context = context;
        this.output = output;
        this.random = random;
        this.hiss = createHiss(context, random);
    }
    // Plays `source` so that it quickly reaches its volume and then dies away. Returns the time at
    // which it ends.
    playFading(source, { start, volume, attack, decay, pan }) {
        const silentAt = start + attack + decay;
        const envelope = new GainNode(this.context, { gain: 0 });
        envelope.gain.setValueAtTime(0, start);
        envelope.gain.linearRampToValueAtTime(volume, start + attack);
        envelope.gain.exponentialRampToValueAtTime(volume * SILENT_SHARE, silentAt);
        envelope.gain.linearRampToValueAtTime(0, silentAt + 0.01);
        const position = new StereoPannerNode(this.context, { pan });
        source.connect(envelope).connect(position).connect(this.output);
        return silentAt + 0.02;
    }
    // Strikes a wooden bar, as on a marimba. `force` is how hard. `resonance` goes from 0 for a
    // short, dull note to 1 for a long, ringing one. `pan` goes from -1 on the left to 1 on the
    // right.
    strikeBar(note, { start, length, force, resonance, pan }) {
        const frequency = frequencyOf(note);
        const volume = 0.25 * force;
        // A low bar rings longer than a high one, but no note lingers far past its length.
        const ringSeconds = 0.13 * 17 ** resonance * Math.sqrt(330 / frequency);
        const decay = Math.min(ringSeconds, length + 0.4);
        // The note itself, and the higher tones that a real bar makes along with it.
        const tones = [
            { ratio: 1, volumeShare: 1, decayShare: 1 },
            { ratio: 2.003, volumeShare: 0.16 + 0.12 * resonance, decayShare: 0.7 },
            { ratio: 3.98, volumeShare: 0.1 * resonance, decayShare: 0.3 },
            { ratio: 6.3, volumeShare: 0.03 * resonance, decayShare: 0.12 },
        ];
        for (const { ratio, volumeShare, decayShare } of tones) {
            const tone = new OscillatorNode(this.context, { frequency: frequency * ratio });
            const toneEnd = this.playFading(tone, {
                start,
                volume: volume * volumeShare,
                attack: 0.004,
                decay: decay * decayShare,
                pan,
            });
            tone.start(start);
            tone.stop(toneEnd);
        }

        // The soft tap of the mallet.
        const tap = new AudioBufferSourceNode(this.context, { buffer: this.hiss });
        const muffler = new BiquadFilterNode(this.context, { type: "lowpass", frequency: 700 });
        const tapEnd = this.playFading(tap.connect(muffler), {
            start,
            volume: 0.9 * volume * (1 - 0.75 * resonance),
            attack: 0.002,
            decay: 0.04,
            pan,
        });
        tap.start(start, this.random(0, 1.9));
        tap.stop(tapEnd);
    }
    // Plays notes together on bowed strings, which take `attack` seconds to reach their volume.
    bowStrings(notes, { start, length, force, attack }) {
        const end = start + length;
        const brightness = new BiquadFilterNode(this.context, { type: "lowpass", Q: 0.5 });
        brightness.frequency.setValueAtTime(2356, start);
        brightness.frequency.setTargetAtTime(1426, start + attack, 0.12);
        // The wooden body of a string instrument strengthens the tones around this frequency.
        const body = new BiquadFilterNode(this.context, {
            type: "peaking",
            frequency: 480,
            Q: 0.8,
            gain: 3,
        });
        const envelope = new GainNode(this.context, { gain: 0 });
        envelope.gain.setValueAtTime(0, start);
        envelope.gain.linearRampToValueAtTime(0.055 * force, start + attack);
        envelope.gain.setTargetAtTime(0.045 * force, start + attack, 0.1);
        envelope.gain.setTargetAtTime(0, end, 0.06);
        brightness.connect(body).connect(envelope).connect(this.output);

        const vibrato = new OscillatorNode(this.context, { frequency: 5.6 });
        const vibratoDepth = new GainNode(this.context, { gain: 0 });
        vibratoDepth.gain.setValueAtTime(0, start + 0.12);
        vibratoDepth.gain.linearRampToValueAtTime(14, start + 0.5);
        vibrato.connect(vibratoDepth);
        vibrato.start(start);
        vibrato.stop(end + 0.5);

        for (const note of notes) {
            // Four violins share each note. As in a real group, they sit in different places from
            // left to right, and each is out of tune by a few hundredths of a semitone.
            for (const mistuning of [-11, -4, 5, 12]) {
                const violin = new OscillatorNode(this.context, {
                    type: "sawtooth",
                    frequency: frequencyOf(note),
                    detune: mistuning + this.random(-2, 2),
                });
                vibratoDepth.connect(violin.detune);
                const position = new StereoPannerNode(this.context, { pan: mistuning / 20 });
                violin.connect(position).connect(brightness);
                violin.start(start);
                violin.stop(end + 0.5);
            }
        }
    }
}

// Plays the two attempts at the tune, and returns the time at which they end.
function playAttempts(instruments, random, start) {
    let time = start;
    for (const { order, beatsPerNote, force, resonance } of ATTEMPTS) {
        order.forEach((tunePosition, i) => {
            // A note in its right place is louder than the others, and comes from the middle.
            const isInPlace = tunePosition === i;
            instruments.strikeBar(TUNE[tunePosition].note, {
                start: time,
                length: 0.35,
                force: isInPlace ? force + 0.102 : force,
                resonance,
                pan: isInPlace ? 0 : random(-0.6, 0.6),
            });
            time += beatsPerNote * BEAT_SECONDS;
        });
    }
    return time;
}

// Plays the tune up to its last note, along with the low notes.
function playTune(instruments, start) {
    const notes = TUNE.slice(0, -1);
    notes.forEach(({ note, startBeat, beatCount }, i) => {
        // The notes grow louder and ring longer as the tune goes on.
        const progress = i / notes.length;
        instruments.strikeBar(note, {
            start: start + startBeat * BEAT_SECONDS,
            length: beatCount * BEAT_SECONDS + 0.2,
            force: 0.48 + 0.4 * progress,
            resonance: 0.55 + 0.4 * progress,
            pan: 0,
        });
    });
    for (const { note, startBeat, beatCount } of LOW_NOTES) {
        instruments.strikeBar(note, {
            start: start + startBeat * BEAT_SECONDS,
            length: beatCount * BEAT_SECONDS,
            force: 0.2 + 0.1 * (startBeat / TUNE.at(-1).startBeat),
            resonance: 0.8,
            pan: -0.3,
        });
    }
}

// Plays the tune's last note, with a chord under it.
function playLastNote(instruments, start, length) {
    const lastNote = TUNE.at(-1).note;
    // The chord's upper notes come in slightly late, so that the notes don't hit all at once.
    const bars = [
        { note: lastNote, delay: 0, force: 1.05, pan: 0 },
        { note: "E3", delay: 0, force: 0.42, pan: -0.35 },
        { note: "B3", delay: 0.022, force: 0.36, pan: 0.35 },
        { note: "G#4", delay: 0.044, force: 0.3, pan: -0.15 },
    ];
    for (const { note, delay, force, pan } of bars) {
        instruments.strikeBar(note, { start: start + delay, length, force, resonance: 1, pan });
    }
    // The strings swell up quietly underneath: the chord, its lowest note, and the tune's last
    // note.
    const strings = [
        { notes: ["B3", "E4", "G#4", "B4"], force: 0.35, attack: 0.2 },
        { notes: ["E3"], force: 0.28, attack: 0.24 },
        { notes: [lastNote], force: 0.315, attack: 0.2 },
    ];
    for (const { notes, force, attack } of strings) {
        instruments.bowStrings(notes, { start: start - 0.02, length, force, attack });
    }
}

// Schedules the whole sound, to begin when the context's clock reaches `start`.
function scheduleCompletionSound(context, start) {
    // Another seed would change the room's echo, and which side each jumbled note comes from.
    const random = createRandom(501);
    const output = createOutput(context, start, random);
    const instruments = new Instruments(context, output, random);

    const tuneStart = playAttempts(instruments, random, start);
    playTune(instruments, tuneStart);
    const lastNoteStart = tuneStart + TUNE.at(-1).startBeat * BEAT_SECONDS;
    // A note lingers for up to 0.4 seconds past its length.
    const lastNoteLength = start + SOUND_SECONDS - lastNoteStart - 0.4;
    playLastNote(instruments, lastNoteStart, lastNoteLength);
}

// Plays the sound on the puzzle page, once the browser allows the page to make sound.
class CompletionSound {
    constructor() {
        this.isPlaying = false;
        // A browser keeps a page silent until someone presses a key, clicks, or taps there. Safari
        // also wants the page's first sound to start during such a press or tap, and a tap counts
        // only once the finger lifts. That's too late for a puzzle finished on a touch screen,
        // where `typing_panel.js` fills in a letter as soon as the finger lands. So the page starts
        // its audio early, at the first press or tap.
        //
        // `pointerdown` is for a mouse. `touchend` is for a finger, since that's when a tap counts.
        for (const eventName of ["keydown", "pointerdown", "touchend"]) {
            // `capture` runs this before the page handles the key or the tap, which may finish the
            // puzzle.
            document.addEventListener(eventName, () => this.startAudio(), { capture: true });
        }
    }
    // Starts the page's audio, if that hasn't happened yet and the browser allows it now. Some
    // keys, such as Escape, don't count as a press.
    async startAudio() {
        if (this.context || !navigator.userActivation.isActive) {
            return;
        }
        this.context = new AudioContext({ sampleRate: SAMPLE_RATE });
        await this.context.resume();
        // Pauses the audio until there's a sound to play. Left running, it would use up a battery
        // and keep a computer from sleeping.
        if (!this.isPlaying) {
            await this.context.suspend();
        }
    }
    // Plays the sound, unless it's still playing from before or the browser hasn't allowed sound
    // yet. A phone's very first tap on the page can't play it either, since the letter goes in
    // before the finger lifts.
    play() {
        if (!this.context || this.isPlaying) {
            return;
        }
        this.isPlaying = true;
        // While the audio is paused, its clock stands still, so scheduling the notes can take as
        // long as it needs. The clock may already run when the first key press finishes the puzzle.
        // The short delay leaves some time for that.
        scheduleCompletionSound(this.context, this.context.currentTime + 0.1);
        this.context.resume();
        // The extra second allows for headphones that lag behind.
        setTimeout(
            () => {
                this.isPlaying = false;
                this.context.suspend();
            },
            (SOUND_SECONDS + 1) * 1000,
        );
    }
}
