export interface SynthesisParams {
  model_id: string;
  voice_id: string;
  text: string;
  speed: number;
}

export interface SynthesisResult {
  sample_rate: number;
  duration_secs: number;
  first_audio_secs: number;
  complete: boolean;
}
