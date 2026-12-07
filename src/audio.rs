//! Sound: the stage theme is a pre-rendered loop in `assets/audio/` (an
//! original heroic synth-rock track, regenerated with `tools/musicgen`); every
//! effect gameplay asks for through the [`SoundEffect`] message is
//! synthesized at startup.

use std::f32::consts::TAU;

use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

use crate::AppSystems;
use crate::state::GamePhase;

pub fn plugin(app: &mut App) {
    app.add_message::<SoundEffect>()
        .init_resource::<Sounds>()
        .add_systems(OnEnter(GamePhase::Playing), start_stage_music)
        .add_systems(Update, play_sound_effects.in_set(AppSystems::Presentation));
}

/// Request to play a one-shot sound effect this frame.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    Shot,
    Spread,
    Laser,
    Missile,
    Jump,
    Hit,
    Boom,
    Death,
    Power,
    BossArrival,
    Victory,
}

#[derive(Resource)]
struct Sounds {
    shot: Handle<AudioSource>,
    spread: Handle<AudioSource>,
    laser: Handle<AudioSource>,
    missile: Handle<AudioSource>,
    jump: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    boom: Handle<AudioSource>,
    death: Handle<AudioSource>,
    power: Handle<AudioSource>,
    boss: Handle<AudioSource>,
    victory: Handle<AudioSource>,
    music: Handle<AudioSource>,
}

impl Sounds {
    fn effect(&self, effect: SoundEffect) -> &Handle<AudioSource> {
        match effect {
            SoundEffect::Shot => &self.shot,
            SoundEffect::Spread => &self.spread,
            SoundEffect::Laser => &self.laser,
            SoundEffect::Missile => &self.missile,
            SoundEffect::Jump => &self.jump,
            SoundEffect::Hit => &self.hit,
            SoundEffect::Boom => &self.boom,
            SoundEffect::Death => &self.death,
            SoundEffect::Power => &self.power,
            SoundEffect::BossArrival => &self.boss,
            SoundEffect::Victory => &self.victory,
        }
    }
}

impl FromWorld for Sounds {
    fn from_world(world: &mut World) -> Self {
        let music = world
            .resource::<AssetServer>()
            .load("audio/stage_theme.ogg");
        let mut sources = world.resource_mut::<Assets<AudioSource>>();
        let mut add = |bytes: Vec<u8>| {
            sources.add(AudioSource {
                bytes: bytes.into(),
            })
        };
        Self {
            shot: add(wav(0.1, shot_wave)),
            spread: add(wav(0.14, spread_wave)),
            laser: add(wav(0.2, laser_wave)),
            missile: add(wav(0.4, missile_wave)),
            jump: add(wav(0.16, jump_wave)),
            hit: add(wav(0.12, hit_wave)),
            boom: add(wav(0.9, boom_wave)),
            death: add(wav(1.1, death_wave)),
            power: add(wav(0.45, power_wave)),
            boss: add(wav(1.3, boss_wave)),
            victory: add(wav(2.2, victory_wave)),
            music,
        }
    }
}

fn play_sound_effects(
    mut commands: Commands,
    mut requests: MessageReader<SoundEffect>,
    sounds: Res<Sounds>,
) {
    for &effect in requests.read() {
        commands.spawn((
            AudioPlayer::new(sounds.effect(effect).clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
}

fn start_stage_music(mut commands: Commands, sounds: Res<Sounds>) {
    commands.spawn((
        DespawnOnExit(GamePhase::Playing),
        AudioPlayer::new(sounds.music.clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.24)),
    ));
}

const RATE: u32 = 44_100;

/// Build a mono 16-bit WAV file from a sample function.
fn wav<F: FnMut(f32) -> f32>(duration: f32, mut sample: F) -> Vec<u8> {
    let count = (duration * RATE as f32) as usize;
    let data_len = count * 2;
    let mut bytes = Vec::with_capacity(44 + data_len);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36u32 + data_len as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&(data_len as u32).to_le_bytes());
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        let value = (sample(t).clamp(-1.0, 1.0) * 28_000.0) as i16;
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn square(phase: f32, duty: f32) -> f32 {
    if phase.fract() < duty { 1.0 } else { -1.0 }
}

fn triangle(phase: f32) -> f32 {
    4.0 * (phase.fract() - 0.5).abs() - 1.0
}

fn hash_noise(t: f32) -> f32 {
    let sample = (t * RATE as f32).floor();
    ((sample * 12.9898).sin() * 43_758.545_3).fract() * 2.0 - 1.0
}

fn note(frequency: f32) -> f32 {
    frequency * TAU
}

fn midi(note_number: i32) -> f32 {
    440.0 * 2.0_f32.powf((note_number as f32 - 69.0) / 12.0)
}

fn attack(local: f32) -> f32 {
    (local / 0.005).min(1.0)
}

// ---------------------------------------------------------------------------
// Effects
// ---------------------------------------------------------------------------

fn shot_wave(t: f32) -> f32 {
    let x = (t / 0.1).min(1.0);
    let frequency = 1250.0 - 780.0 * x;
    square(t * frequency, 0.5) * (-t * 34.0).exp() * 0.24
}

fn spread_wave(t: f32) -> f32 {
    let x = (t / 0.14).min(1.0);
    let frequency = 900.0 - 500.0 * x;
    let a = square(t * frequency, 0.3) * (-t * 22.0).exp();
    let b = square((t + 0.03) * frequency * 1.5, 0.3) * (-(t + 0.03) * 24.0).exp();
    (a + b) * 0.18
}

fn laser_wave(t: f32) -> f32 {
    let x = (t / 0.2).min(1.0);
    let frequency = 700.0 + 1700.0 * (1.0 - x) * (1.0 - x);
    let value = square(t * frequency, 0.2) * 0.2 + square(t * frequency * 0.5 + 0.25, 0.5) * 0.08;
    value * (-t * 12.0).exp()
}

fn missile_wave(t: f32) -> f32 {
    let x = (t / 0.4).min(1.0);
    let whoosh = hash_noise(t) * (1.0 - x).powf(2.0) * 0.14;
    let frequency = 300.0 - 150.0 * x;
    let tone = square(t * frequency, 0.35) * (1.0 - x) * 0.1;
    (whoosh + tone) * (-t * 2.0).exp()
}

fn jump_wave(t: f32) -> f32 {
    let x = (t / 0.16).min(1.0);
    let frequency = 260.0 + 520.0 * x;
    square(t * frequency, 0.25) * (1.0 - x).powf(0.8) * 0.2
}

fn hit_wave(t: f32) -> f32 {
    let x = (t / 0.12).min(1.0);
    let frequency = 1700.0 - 800.0 * x;
    let blip = square(t * frequency, 0.5) * (-t * 30.0).exp() * 0.2;
    let spark = hash_noise(t) * (-t * 60.0).exp() * 0.1;
    (blip + spark).clamp(-1.0, 1.0)
}

fn boom_wave(t: f32) -> f32 {
    let x = (t / 0.9).min(1.0);
    let cutoff = 520.0 * (1.0 - x) * (1.0 - x) + 60.0;
    let a = 1.0 - (-TAU * cutoff / RATE as f32).exp();
    // Cheap one-pole low pass by integrating the noise in time.
    let low = hash_noise(t) * a * 8.0;
    let rumble = low * (-t * 2.4).exp();
    let sub = (note(60.0 - 22.0 * x) * t).sin() * (-t * 3.2).exp() * 0.4;
    ((rumble + sub) * 1.6).tanh() * 0.8
}

fn death_wave(t: f32) -> f32 {
    let x = (t / 1.1).min(1.0);
    let frequency = 620.0 * (1.0 - x).powf(1.5) + 55.0;
    let tone = square(t * frequency, 0.4) * (1.0 - x).powf(1.2) * 0.2;
    let blast = hash_noise(t) * (-t * 4.0).exp() * 0.16;
    (tone + blast).clamp(-1.0, 1.0)
}

fn power_wave(t: f32) -> f32 {
    const NOTES: [i32; 5] = [69, 73, 76, 81, 85];
    let step = ((t / 0.07) as usize).min(NOTES.len() - 1);
    let local = t - step as f32 * 0.07;
    let env = attack(local) * (1.0 - local / 0.09).max(0.0);
    let frequency = midi(NOTES[step] + 12);
    (square(t * frequency, 0.25) * 0.14 + (note(frequency) * t).sin() * 0.06) * env
}

fn boss_wave(t: f32) -> f32 {
    let x = (t / 1.3).min(1.0);
    let frequency = 92.0 + 36.0 * x;
    let low = triangle(t * frequency) * 0.26 + (note(frequency * 0.5) * t).sin() * 0.16;
    let pulse = square(t * frequency * 1.01, 0.35) * 0.08 * (1.0 - x);
    (low + pulse) * (1.0 - x).powf(0.6)
}

fn victory_wave(t: f32) -> f32 {
    const STEP: f32 = 0.3;
    const BASS: [i32; 6] = [45, 45, 41, 43, 45, 45];
    const LEAD: [i32; 6] = [81, 84, 88, 86, 88, 93];
    const CHORD: [i32; 3] = [69, 72, 76];

    let step = ((t / STEP) as usize).min(BASS.len() - 1);
    let local = t - step as f32 * STEP;
    let env = attack(local) * (1.0 - local / STEP).max(0.0).powf(0.9);

    let bass = triangle(t * midi(BASS[step])) * 0.24 * env;
    let lead_frequency = midi(LEAD[step]);
    let lead = (square(t * lead_frequency, 0.25) * 0.13
        + (note(lead_frequency * 2.0) * t).sin() * 0.04)
        * env;
    let mut pad = 0.0;
    for &chord_note in &CHORD {
        let phase = note(midi(chord_note + 12)) * t;
        pad += phase.sin() * 0.03;
    }
    pad *= (-t * 1.1).exp();
    ((bass + lead + pad) * (-t * 0.7).exp()).clamp(-1.0, 1.0)
}
