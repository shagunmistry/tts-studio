export interface SynthesisParams {
  model_id: string;
  voice_id: string;
  text: string;
  speed: number;
}

export interface SynthesisResult {
  audio_data: number[];
  sample_rate: number;
  duration_secs: number;
}
