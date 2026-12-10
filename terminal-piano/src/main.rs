use std::{collections::HashMap, env, fs, io::{self, Write}, sync::{Arc, Mutex}, time::{Duration, Instant}};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossterm::{cursor, event::{self, Event, KeyCode, KeyEventKind}, execute, terminal};
use midly::{Smf, TrackEventKind, MidiMessage, MetaMessage, Format, Header, Timing, Track, TrackEvent, TrackEventKind as OutKind, MidiMessage as OutMessage, num::{u4,u7,u15,u24,u28}};

#[derive(Clone, Copy)] struct Voice { note:u8, phase:f32, velocity:f32, released:bool, release:f32, auto_release:f32 }
type Synth = Arc<Mutex<Vec<Voice>>>;
#[derive(Clone, Copy, Debug)] struct MidiEvent { ms:u64, note:u8, vel:u8, on:bool }
#[derive(Clone, Debug)] struct Recorded { note:u8, vel:u8, start:u64, end:u64 }

fn hz(note:u8)->f32 { 440.0 * 2.0_f32.powf((note as f32-69.0)/12.0) }
fn start_voice(s:&Synth,n:u8,v:u8){
 if let Ok(mut a)=s.lock(){ a.retain(|x|x.note!=n); a.push(Voice{note:n,phase:0.0,velocity:v as f32/127.0,released:false,release:1.0,auto_release:0.0}); }
}
fn start_live_voice(s:&Synth,n:u8,v:u8){
 if let Ok(mut a)=s.lock(){ a.retain(|x|x.note!=n); a.push(Voice{note:n,phase:0.0,velocity:v as f32/127.0,released:false,release:1.0,auto_release:0.65}); }
}
fn stop_voice(s:&Synth,n:u8){ if let Ok(mut a)=s.lock(){ for x in a.iter_mut().filter(|x|x.note==n){x.released=true;} } }
fn audio(s:Synth)->Result<cpal::Stream,String>{
 let host=cpal::default_host(); let dev=host.default_output_device().ok_or("No audio output device found")?;
 let cfg=dev.default_output_config().map_err(|e|e.to_string())?;
 if cfg.sample_format()!=cpal::SampleFormat::F32 { return Err(format!("Audio device format {:?} is not F32; choose a device with float output",cfg.sample_format())); }
 let rate=cfg.sample_rate().0 as f32; let channels=cfg.channels() as usize;
 let stream=dev.build_output_stream(&cfg.into(),move |out:&mut [f32],_|{
  if let Ok(mut voices)=s.lock(){
   for frame in out.chunks_mut(channels){ let mut sample=0.0f32;
    for v in voices.iter_mut(){ let f=hz(v.note); let phase=v.phase;
     let sine=(phase*std::f32::consts::TAU).sin(); let tri=2.0*(2.0*(phase-((phase+0.5).floor())).abs())-1.0;
     let tone=0.82*sine+0.18*tri;
     if v.auto_release>0.0 { v.auto_release=(v.auto_release-1.0/rate).max(0.0); if v.auto_release==0.0 { v.released=true; } }
     let env=if v.released { v.release=(v.release-1.0/(rate*0.22)).max(0.0); v.release } else { 1.0 };
     sample += tone*v.velocity*env*0.16; v.phase=(phase+f/rate)%1.0;
    }
    let y=sample.tanh(); for ch in frame { *ch=y; }
   }
   voices.retain(|v|!v.released||v.release>0.001);
  } else { for x in out.iter_mut(){*x=0.0;} }
 },|e|eprintln!("Audio stream: {e}"),None).map_err(|e|e.to_string())?;
 stream.play().map_err(|e|e.to_string())?; Ok(stream)
}
fn key_note(c:char,oct:i8)->Option<u8>{
 let base=48i16+oct as i16*12;
 let sem=match c.to_ascii_lowercase(){'z'=>0,'s'=>1,'x'=>2,'d'=>3,'c'=>4,'v'=>5,'g'=>6,'b'=>7,'h'=>8,'n'=>9,'j'=>10,'m'=>11,','=>12,'k'=>13,'.'=>14,';'=>15,'/'=>16,_=>return None};
 let n=base+sem; if (0..=127).contains(&n){Some(n as u8)}else{None}
}
fn load_midi(path:&str)->Result<Vec<MidiEvent>,String>{
 let bytes=fs::read(path).map_err(|e|e.to_string())?;
 let smf=Smf::parse(&bytes).map_err(|e|format!("MIDI parse: {e}"))?;
 let ppq=match smf.header.timing { Timing::Metrical(t)=>t.as_int() as u64, _=>return Err("SMPTE MIDI timing is not supported".into()) };
 let mut raw:Vec<(u64,Option<u64>,Option<(u8,u8,bool)>)>=Vec::new();
 for track in &smf.tracks {
  let mut tick=0u64;
  for ev in track {
   tick=tick.saturating_add(ev.delta.as_int() as u64);
   match ev.kind {
    TrackEventKind::Meta(MetaMessage::Tempo(t))=>raw.push((tick,Some(t.as_int() as u64),None)),
    TrackEventKind::Midi{message,..}=>match message {
     MidiMessage::NoteOn{key,vel}=>raw.push((tick,None,Some((key.as_int(),vel.as_int(),vel.as_int()>0)))),
     MidiMessage::NoteOff{key,..}=>raw.push((tick,None,Some((key.as_int(),0,false)))),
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
  if let Some((note,vel,on))=note {events.push(MidiEvent{ms:micros/1000,note,vel,on});}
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
fn draw(events:&[MidiEvent],pos:u64,recording:bool,looping:bool,oct:i8,tempo:f32){
 let (w,h)=terminal::size().unwrap_or((80,24));
 let width=(w as usize).saturating_sub(4).max(1);
 let height=(h as usize).saturating_sub(7).max(5);
 let horizon=4000u64;
 let mut grid=vec![vec![' ';width];height];
 for e in events.iter().filter(|e|e.on && e.ms>=pos && e.ms<=pos+horizon){
  if !(36..=84).contains(&e.note){continue;}
  let x=((e.note-36) as usize * width.saturating_sub(1))/48;
  let until=e.ms-pos;
  let y=height.saturating_sub(1).saturating_sub((until as usize*height/horizon as usize).min(height-1));
  grid[y][x]='●';
 }
 let mut out=String::new();
 out.push_str("\x1b[H\x1b[2J");
 out.push_str("╔════════════════════════════════ TERMINAL PIANO ═══════════════════════════════╗\n");
 out.push_str(&format!("║ Octave {:+} | Tempo {:>3.0}% | REC {} | LOOP {} | Position {:>7} ms             ║\n",oct,tempo*100.0,if recording{"●"}else{"○"},if looping{"ON"}else{"OFF"},pos));
 out.push_str("║ WATER DROP / MIDI NOTES: falling markers show upcoming note-on events         ║\n");
 out.push_str("║ Keys Z S X D C V G B H N J M , K . ; / | O open | P play | R rec | W save     ║\n");
 out.push_str("║ +/- octave | [ ] tempo | L loop | SPACE stop | Q quit                       ║\n");
 for row in grid { out.push_str("║ "); for cell in row {out.push(cell);} out.push_str(" ║\n"); }
 out.push_str("╚══════════════════════════════════════════════════════════════════════════════╝\n");
 let _=io::stdout().write_all(out.as_bytes()); let _=io::stdout().flush();
}
fn main(){ if let Err(e)=run(){eprintln!("Error: {e}");std::process::exit(1);} }
fn run()->Result<(),String>{
 let args:Vec<String>=env::args().collect(); let mut midi_path=args.get(1).cloned(); let synth:Synth=Arc::new(Mutex::new(Vec::new())); let _stream=audio(synth.clone())?;
 let mut midi=Vec::new(); if let Some(p)=midi_path.as_deref(){midi=load_midi(p)?;}
 terminal::enable_raw_mode().map_err(|e|e.to_string())?; execute!(io::stdout(),terminal::EnterAlternateScreen,cursor::Hide).map_err(|e|e.to_string())?;
 let mut oct=0i8; let mut tempo=1.0f32; let mut recording=false; let mut looping=false; let mut playing=false; let mut started=Instant::now(); let mut cursor_idx=0usize; let mut recorded:Vec<Recorded>=Vec::new(); let mut active:HashMap<u8,(u64,u8)>=HashMap::new(); let mut last_draw=Instant::now(); let mut play_pos=0u64; let mut record_started:Option<Instant>=None;
 let result=(||->Result<(),String>{ loop {
  let now=Instant::now();
  if recording && !playing { if let Some(origin)=record_started { play_pos=origin.elapsed().as_millis() as u64; } }
  if playing&&!midi.is_empty(){play_pos=((now-started).as_millis() as f32*tempo) as u64;
   while cursor_idx<midi.len()&&midi[cursor_idx].ms<=play_pos {let e=midi[cursor_idx];if e.on{start_voice(&synth,e.note,e.vel)}else{stop_voice(&synth,e.note)}cursor_idx+=1;}
   let end=midi.last().unwrap().ms.max(1) as f32;
   if play_pos>end {if looping{cursor_idx=0;started=Instant::now();play_pos=0;for e in &midi { stop_voice(&synth,e.note); }}else{playing=false;}}
  }
  if last_draw.elapsed()>Duration::from_millis(50){draw(&midi,play_pos,recording,looping,oct,tempo);last_draw=Instant::now();}
  if event::poll(Duration::from_millis(10)).map_err(|e|e.to_string())? {if let Event::Key(k)=event::read().map_err(|e|e.to_string())? {if k.kind==KeyEventKind::Release{ if let KeyCode::Char(c)=k.code { if let Some(n)=key_note(c,oct) { stop_voice(&synth,n); if let Some((s,v))=active.remove(&n) { recorded.push(Recorded{note:n,vel:v,start:s,end:play_pos.max(s+80)}); } } } continue; } match k.code {
   KeyCode::Char('q')=>break,KeyCode::Char('r')=>{recording=!recording;if recording{record_started=Some(Instant::now());play_pos=0;}else{record_started=None;for (n,(s,v)) in active.drain(){recorded.push(Recorded{note:n,vel:v,start:s,end:play_pos.max(s+180)});}}},
   KeyCode::Char('l')=>looping=!looping,KeyCode::Char('p')=>{playing=!playing;if playing{started=Instant::now();cursor_idx=0;play_pos=0;}else{for e in &midi{stop_voice(&synth,e.note);}}},KeyCode::Char(' ')=>{playing=false;cursor_idx=0;play_pos=0;if let Ok(mut a)=synth.lock(){a.clear();}},
   KeyCode::Char('+')|KeyCode::Char('=')=>oct=(oct+1).min(3),KeyCode::Char('-')=>oct=(oct-1).max(-3),KeyCode::Char(']')=>tempo=(tempo+0.05).min(2.0),KeyCode::Char('[')=>tempo=(tempo-0.05).max(0.5),
   KeyCode::Char('w')=>{let p="recording.mid";save_midi(p,&recorded)?;},
   KeyCode::Char('o')=>{terminal::disable_raw_mode().ok();execute!(io::stdout(),terminal::LeaveAlternateScreen,cursor::Show).ok();print!("\nMIDI file path: ");io::stdout().flush().ok();let mut p=String::new();io::stdin().read_line(&mut p).ok();let _=terminal::enable_raw_mode();execute!(io::stdout(),terminal::EnterAlternateScreen,cursor::Hide).ok();let p=p.trim();if !p.is_empty(){match load_midi(p){Ok(m)=>{midi=m;midi_path=Some(p.to_string());playing=false;cursor_idx=0;},Err(e)=>eprintln!("{e}")}}},
   KeyCode::Char(c)=>if let Some(n)=key_note(c,oct){start_live_voice(&synth,n,100);if recording{active.insert(n,(play_pos,100));}},_=>{}
  }}}
 }
 Ok(())})();
 terminal::disable_raw_mode().ok();execute!(io::stdout(),terminal::LeaveAlternateScreen,cursor::Show).ok();result
}
