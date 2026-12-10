use std::{collections::{HashMap, HashSet}, env, fs::{self, File}, io::{self, Write}, path::PathBuf, sync::mpsc::{sync_channel, Receiver, SyncSender}, time::{Duration, Instant}};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
use crossterm::{cursor, event::{self, Event, KeyCode, KeyEventKind}, execute, terminal};
use midly::{Smf, TrackEventKind, MidiMessage, MetaMessage, Format, Header, Timing, Track, TrackEvent, TrackEventKind as OutKind, MidiMessage as OutMessage, num::{u4,u7,u15,u24,u28}};

#[derive(Clone, Copy, Debug)]
struct MidiEvent { ms:u64, channel:u8, note:u8, vel:u8, on:bool }
#[derive(Clone, Debug)]
struct Recorded { note:u8, vel:u8, start:u64, end:u64 }
#[derive(Clone, Copy)]
enum AudioCommand {
    NoteOn { channel:u8, note:u8, velocity:u8 },
    NoteOff { channel:u8, note:u8 },
    AllNotesOff,
}
const SF2_FILE: &str = "GeneralUser-GS.sf2";
const KEY_LAYOUT: [char;17] = ['z','s','x','d','c','v','g','b','h','n','j','m',',','k','.',';','/'];
const LIVE_NOTE_GATE_MS: u64 = 160;
const KEY_REPEAT_GUARD_MS: u64 = 180;

fn soundfont_path() -> Result<PathBuf,String> {
    let mut paths=Vec::new();
    if let Ok(path)=env::var("TERMINAL_PIANO_SF2") { paths.push(PathBuf::from(path)); }
    if let Ok(exe)=env::current_exe() {
        if let Some(parent)=exe.parent() {
            paths.push(parent.join(SF2_FILE));
            paths.push(parent.join("assets").join(SF2_FILE));
        }
    }
    if let Ok(cwd)=env::current_dir() {
        paths.push(cwd.join(SF2_FILE));
        paths.push(cwd.join("assets").join(SF2_FILE));
    }
    paths.into_iter().find(|p|p.is_file()).ok_or_else(||format!(
        "SoundFont asset {SF2_FILE} not found. Keep it next to the executable or set TERMINAL_PIANO_SF2."
    ))
}

fn load_soundfont() -> Result<std::sync::Arc<SoundFont>,String> {
    let path=soundfont_path()?;
    let mut file=File::open(&path).map_err(|e|format!("Cannot open {}: {e}",path.display()))?;
    let font=SoundFont::new(&mut file).map_err(|e|format!("Invalid SoundFont {}: {e}",path.display()))?;
    Ok(std::sync::Arc::new(font))
}

fn make_synth(font:&std::sync::Arc<SoundFont>,rate:i32)->Result<Synthesizer,String> {
    let mut settings=SynthesizerSettings::new(rate);
    settings.maximum_polyphony=128;
    settings.enable_reverb_and_chorus=true;
    let mut synth=Synthesizer::new(font,&settings).map_err(|e|format!("Synth init failed: {e}"))?;
    synth.set_master_volume(0.50);
    Ok(synth)
}

fn send_audio(tx:&SyncSender<AudioCommand>,command:AudioCommand) { let _=tx.try_send(command); }

fn audio(font:std::sync::Arc<SoundFont>)->Result<(cpal::Stream,SyncSender<AudioCommand>),String> {
    let host=cpal::default_host();
    let device=host.default_output_device().ok_or("No audio output device found")?;
    let supported=device.default_output_config().map_err(|e|format!("Audio config: {e}"))?;
    if supported.sample_format()!=cpal::SampleFormat::F32 {
        return Err(format!("Audio device format {:?} is unsupported; F32 output is required.",supported.sample_format()));
    }
    let channels=supported.channels() as usize;
    let mut synth=make_synth(&font,supported.sample_rate().0 as i32)?;
    let (tx,rx):(SyncSender<AudioCommand>,Receiver<AudioCommand>)=sync_channel(512);
    let mut left=vec![0.0_f32;2048];
    let mut right=vec![0.0_f32;2048];
    let stream=device.build_output_stream(
        &supported.into(),
        move |output:&mut [f32],_| {
            while let Ok(command)=rx.try_recv() {
                match command {
                    AudioCommand::NoteOn{channel,note,velocity}=>{synth.note_on(channel as i32,note as i32,velocity as i32);}
                    AudioCommand::NoteOff{channel,note}=>{synth.note_off(channel as i32,note as i32);}
                    AudioCommand::AllNotesOff=>synth.note_off_all(false),
                }
            }
            let frame_count=output.len()/channels.max(1);
            left.resize(frame_count,0.0);
            right.resize(frame_count,0.0);
            synth.render(&mut left[..frame_count],&mut right[..frame_count]);
            for (index,frame) in output.chunks_mut(channels.max(1)).enumerate() {
                let l=left[index]*0.82;
                let r=right[index]*0.82;
                for (channel,sample) in frame.iter_mut().enumerate() {
                    let value=match channel {0=>l,1=>r,_=>(l+r)*0.5};
                    *sample=(value * 1.35).tanh();
                }
            }
        },
        |err|eprintln!("Audio output error: {err}"),
        None
    ).map_err(|e|format!("Cannot create audio stream: {e}"))?;
    stream.play().map_err(|e|format!("Cannot start audio: {e}"))?;
    Ok((stream,tx))
}

fn self_test(font:&std::sync::Arc<SoundFont>)->Result<(),String> {
    let mut synth=make_synth(font,44_100)?;
    synth.note_on(0,60,100); synth.note_on(0,64,100); synth.note_on(0,67,100);
    let mut left=vec![0.0_f32;11_025]; let mut right=vec![0.0_f32;11_025];
    synth.render(&mut left,&mut right);
    let energy=left.iter().zip(right.iter()).map(|(l,r)|(l*l+r*r)*0.5).sum::<f32>()/left.len() as f32;
    let rms=energy.sqrt();
    if !rms.is_finite()||rms<0.00001{return Err(format!("SoundFont produced silence in chord test (RMS {rms:.8})."));}
    println!("SoundFont OK: C-E-G chord rendered with stereo RMS {rms:.5}.");
    Ok(())
}

fn key_note(c:char,oct:i8)->Option<u8>{
    let index=KEY_LAYOUT.iter().position(|key|*key==c.to_ascii_lowercase())?;
    let note=48_i16+oct as i16*12+index as i16;
    (0..=127).contains(&note).then_some(note as u8)
}
fn note_name(note:u8)->String {
    const NAMES:[&str;12]=["C","C#","D","D#","E","F","F#","G","G#","A","A#","B"];
    format!("{}{}",NAMES[(note%12) as usize],note/12-1)
}

fn load_midi(path:&str)->Result<Vec<MidiEvent>,String>{
 let bytes=fs::read(path).map_err(|e|e.to_string())?;
 let smf=Smf::parse(&bytes).map_err(|e|format!("MIDI parse: {e}"))?;
 let ppq=match smf.header.timing { Timing::Metrical(t)=>t.as_int() as u64, _=>return Err("SMPTE MIDI timing is not supported".into()) };
 let mut raw:Vec<(u64,Option<u64>,Option<(u8,u8,u8,bool)>)>=Vec::new();
 for track in &smf.tracks {
  let mut tick=0u64;
  for ev in track {
   tick=tick.saturating_add(ev.delta.as_int() as u64);
   match ev.kind {
    TrackEventKind::Meta(MetaMessage::Tempo(t))=>raw.push((tick,Some(t.as_int() as u64),None)),
    TrackEventKind::Midi{channel,message}=>match message {
     MidiMessage::NoteOn{key,vel}=>raw.push((tick,None,Some((channel.as_int(),key.as_int(),vel.as_int(),vel.as_int()>0)))),
     MidiMessage::NoteOff{key,..}=>raw.push((tick,None,Some((channel.as_int(),key.as_int(),0,false)))),
     _=>{}
    },
    _=>{}
   }
  }
 }
 raw.sort_by_key(|e|(e.0,if e.1.is_some(){0u8}else{1u8}));
 let mut events=Vec::new(); let mut last_tick=0u64; let mut micros=0u64; let mut tempo=500_000u64;
 for (tick,new_tempo,note) in raw {
  let delta=tick.saturating_sub(last_tick);
  micros=micros.saturating_add(delta.saturating_mul(tempo)/ppq.max(1));
  last_tick=tick;
  if let Some(t)=new_tempo {tempo=t.max(1);}
  if let Some((channel,note,vel,on))=note {events.push(MidiEvent{ms:micros/1000,channel,note,vel,on});}
 }
 events.sort_by_key(|e|e.ms);
 if events.is_empty(){return Err("No note events found in MIDI".into());}
 Ok(events)
}

fn save_midi(path:&str,notes:&[Recorded])->Result<(),String>{
 let mut events:Vec<(u64,bool,u8,u8)>=Vec::new(); for n in notes {events.push((n.start,true,n.note,n.vel));events.push((n.end.max(n.start+80),false,n.note,0));}
 events.sort_by_key(|x|x.0); let mut track=Track::new(); let mut last=0u64;
 track.push(TrackEvent{delta:u28::new(0),kind:OutKind::Meta(MetaMessage::Tempo(u24::new(500_000)))});
 for (ms,on,n,v) in events {let tick=ms*480/500;let d=tick.saturating_sub(last);last=tick;let msg=if on{OutMessage::NoteOn{key:u7::new(n),vel:u7::new(v)}}else{OutMessage::NoteOff{key:u7::new(n),vel:u7::new(0)}};track.push(TrackEvent{delta:u28::new(d.min(0x0fff_ffff) as u32),kind:OutKind::Midi{channel:u4::new(0),message:msg}});}
 track.push(TrackEvent{delta:u28::new(0),kind:OutKind::Meta(MetaMessage::EndOfTrack)});
 let smf=Smf{header:Header{format:Format::SingleTrack,timing:Timing::Metrical(u15::new(480))},tracks:vec![track]}; let mut f=fs::File::create(path).map_err(|e|e.to_string())?; smf.write_std(&mut f).map_err(|e|e.to_string())
}
fn draw(events:&[MidiEvent],pos:u64,recording:bool,looping:bool,oct:i8,tempo:f32,highlighted:&HashSet<u8>){
 let (w,h)=terminal::size().unwrap_or((80,24));
 let width=(w as usize).saturating_sub(4).max(1);
 let height=(h as usize).saturating_sub(12).max(4);
 let horizon=4000_u64;
 let mut grid=vec![vec![' ';width];height];
 for e in events.iter().filter(|e|e.on&&e.ms>=pos&&e.ms<=pos+horizon){
  if !(36..=84).contains(&e.note){continue;}
  let x=((e.note-36) as usize*width.saturating_sub(1))/48;
  let until=e.ms-pos;
  let y=height.saturating_sub(1).saturating_sub((until as usize*height/horizon as usize).min(height-1));
  grid[y][x]='●';
 }
 let mut active:Vec<u8>=highlighted.iter().copied().collect(); active.sort_unstable();
 let names=active.iter().take(8).map(|n|note_name(*n)).collect::<Vec<_>>().join(" ");
 let mut out=String::new();
 out.push_str("\x1b[H\x1b[2J");
 out.push_str("╔══════════════════════════════ TERMINAL PIANO ═══════════════════════════════╗\n");
 out.push_str(&format!("║ GeneralUser GS / Acoustic Piano | Octave {:+} | Tempo {:>3.0}% | REC {} | LOOP {} ║\n",oct,tempo*100.0,if recording{"●"}else{"○"},if looping{"ON"}else{"OFF"}));
 out.push_str(&format!("║ Position {:>7} ms | Notes: {:<54} ║\n",pos,names));
 out.push_str("║ WATER DROP / MIDI — upcoming notes fall toward the keyboard                ║\n");
 for row in grid {out.push_str("║ ");for cell in row{out.push(cell);}out.push_str(" ║\n");}
 out.push_str("║ TAP MODE — each press plays one short piano note; holding is not required                 ║\n");
 for row in 0..2 {
  out.push_str("║ ");
  for sem in 0..12 {
   let index=row*12+sem;
   if index>=KEY_LAYOUT.len(){continue;}
   let note=(48_i16+oct as i16*12+index as i16) as u8;
   let black=[1,3,6,8,10].contains(&(sem as u8));
   if highlighted.contains(&note){out.push_str("\x1b[30;102m");}
   else if black{out.push_str("\x1b[97;40m");}
   else{out.push_str("\x1b[30;47m");}
   out.push('[');out.push_str(&format!("{:<3}{}",note_name(note),KEY_LAYOUT[index]));out.push(']');
   out.push_str("\x1b[0m");
  }
  out.push_str("║\n");
 }
 out.push_str("║ Tap Z S X D C V G B H N J M , K . ; / | +/- octave | [ ] tempo | Q quit   ║\n");
 out.push_str("║ O open MIDI | P play/pause | SPACE stop | L loop | R record | W save MIDI ║\n");
 out.push_str("╚════════════════════════════════════════════════════════════════════════════╝\n");
 let _=io::stdout().write_all(out.as_bytes());let _=io::stdout().flush();
}

fn main(){if let Err(e)=run(){eprintln!("Error: {e}");std::process::exit(1);}}
fn run()->Result<(),String>{
 let args:Vec<String>=env::args().collect();
 let font=load_soundfont()?;
 if args.iter().any(|arg|arg=="--self-test"){return self_test(&font);}
 let (stream,tx)=audio(font)?;
 let mut midi=Vec::new();if let Some(path)=args.get(1){midi=load_midi(path)?;}
 terminal::enable_raw_mode().map_err(|e|e.to_string())?;
 execute!(io::stdout(),terminal::EnterAlternateScreen,cursor::Hide).map_err(|e|e.to_string())?;
 let mut oct=0_i8;let mut tempo=1.0_f32;let mut recording=false;let mut looping=false;let mut playing=false;
 let mut started=Instant::now();let mut record_started:Option<Instant>=None;let mut cursor_idx=0_usize;
 let mut recorded:Vec<Recorded>=Vec::new();
 let mut active:HashMap<u8,(u64,u8,Instant)>=HashMap::new();
 let mut last_key_event:HashMap<u8,Instant>=HashMap::new();
 let mut flash:HashMap<u8,Instant>=HashMap::new();
 let mut midi_active:HashSet<(u8,u8)>=HashSet::new();
 let mut last_draw=Instant::now();let mut play_pos=0_u64;

 let result=(||->Result<(),String>{loop{
  let now=Instant::now();
  if recording&&!playing{if let Some(origin)=record_started{play_pos=origin.elapsed().as_millis() as u64;}}
  let expired:Vec<u8>=active.iter().filter_map(|(n,(_,_,deadline))|(*deadline<=now).then_some(*n)).collect();
  for note in expired{
   send_audio(&tx,AudioCommand::NoteOff{channel:0,note});
   if let Some((start,vel,_))=active.remove(&note){if recording{recorded.push(Recorded{note,vel,start,end:play_pos.max(start+LIVE_NOTE_GATE_MS)});}}
  }
  flash.retain(|_,until|*until>now);

  if playing&&!midi.is_empty(){
   play_pos=(now.duration_since(started).as_millis() as f32*tempo) as u64;
   while cursor_idx<midi.len()&&midi[cursor_idx].ms<=play_pos{
    let e=midi[cursor_idx];
    if e.on{
     send_audio(&tx,AudioCommand::NoteOn{channel:e.channel,note:e.note,velocity:e.vel});
     midi_active.insert((e.channel,e.note));
    }else{
     send_audio(&tx,AudioCommand::NoteOff{channel:e.channel,note:e.note});
     midi_active.remove(&(e.channel,e.note));
    }
    cursor_idx+=1;
   }
   let end=midi.last().map(|e|e.ms).unwrap_or(0).saturating_add(250);
   if play_pos>end{
    if looping{send_audio(&tx,AudioCommand::AllNotesOff);midi_active.clear();cursor_idx=0;play_pos=0;started=Instant::now();}
    else{playing=false;send_audio(&tx,AudioCommand::AllNotesOff);midi_active.clear();}
   }
  }

  let mut highlighted:HashSet<u8>=midi_active.iter().map(|(_,note)|*note).collect();
  highlighted.extend(active.keys().copied());highlighted.extend(flash.keys().copied());
  if last_draw.elapsed()>Duration::from_millis(40){draw(&midi,play_pos,recording,looping,oct,tempo,&highlighted);last_draw=now;}

  if event::poll(Duration::from_millis(8)).map_err(|e|e.to_string())?{
   if let Event::Key(k)=event::read().map_err(|e|e.to_string())?{
    if k.kind==KeyEventKind::Release {
     // A key-up only resets the autorepeat guard; note length is independent of hold.
     if let KeyCode::Char(c)=k.code {
      if let Some(note)=key_note(c,oct){last_key_event.remove(&note);}
     }
     continue;
    }
    if k.kind==KeyEventKind::Repeat { continue; }
    match k.code{
     KeyCode::Char('q')|KeyCode::Esc=>break,
     KeyCode::Char('r')=>{
      recording=!recording;
      if recording{record_started=Some(Instant::now());play_pos=0;}
      else{
       record_started=None;
       for (note,(start,vel,_)) in active.drain(){
        send_audio(&tx,AudioCommand::NoteOff{channel:0,note});
        recorded.push(Recorded{note,vel,start,end:play_pos.max(start+80)});
       }
      }
     },
     KeyCode::Char('l')=>looping=!looping,
     KeyCode::Char('p')=>{
      if midi.is_empty(){continue;}
      playing=!playing;
      if playing{started=Instant::now();cursor_idx=0;play_pos=0;midi_active.clear();send_audio(&tx,AudioCommand::AllNotesOff);}
      else{send_audio(&tx,AudioCommand::AllNotesOff);midi_active.clear();}
     },
     KeyCode::Char(' ')=>{
      playing=false;cursor_idx=0;play_pos=0;midi_active.clear();send_audio(&tx,AudioCommand::AllNotesOff);
     },
     KeyCode::Char('+')|KeyCode::Char('=')=>oct=(oct+1).min(3),
     KeyCode::Char('-')=>oct=(oct-1).max(-3),
     KeyCode::Char(']')=>tempo=(tempo+0.05).min(2.0),
     KeyCode::Char('[')=>tempo=(tempo-0.05).max(0.5),
     KeyCode::Char('w')=>save_midi("recording.mid",&recorded)?,
     KeyCode::Char('o')=>{
      terminal::disable_raw_mode().ok();execute!(io::stdout(),terminal::LeaveAlternateScreen,cursor::Show).ok();
      print!("\nMIDI file path: ");let _=io::stdout().flush();let mut path=String::new();let _=io::stdin().read_line(&mut path);
      let _=terminal::enable_raw_mode();execute!(io::stdout(),terminal::EnterAlternateScreen,cursor::Hide).ok();
      let path=path.trim();
      if !path.is_empty(){match load_midi(path){
       Ok(events)=>{midi=events;playing=false;cursor_idx=0;play_pos=0;midi_active.clear();send_audio(&tx,AudioCommand::AllNotesOff);}
       Err(err)=>eprintln!("{err}")
      }}
     },
     KeyCode::Char(c)=>{
      if let Some(note)=key_note(c,oct){
       let is_repeat=last_key_event.get(&note)
        .map(|last|now.duration_since(*last)<Duration::from_millis(KEY_REPEAT_GUARD_MS))
        .unwrap_or(false);
       last_key_event.insert(note,now);
       if is_repeat || active.contains_key(&note) { continue; }

       // One key press creates one independent sampled-piano voice. A fixed
       // gate releases the note automatically; no key hold is needed.
       send_audio(&tx,AudioCommand::NoteOn{channel:0,note,velocity:96});
       active.insert(note,(play_pos,96,now+Duration::from_millis(LIVE_NOTE_GATE_MS)));
       flash.insert(note,now+Duration::from_millis(280));
      }
     },
     _=>{}
    }
   }
  }
 }
 Ok(())})();
 send_audio(&tx,AudioCommand::AllNotesOff);
 drop(tx);drop(stream);
 terminal::disable_raw_mode().ok();execute!(io::stdout(),terminal::LeaveAlternateScreen,cursor::Show).ok();
 result
}
