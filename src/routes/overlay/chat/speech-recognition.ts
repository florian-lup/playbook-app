type SpeechRecognitionResultLike = {
	readonly isFinal: boolean;
	readonly 0: { readonly transcript: string };
};

type SpeechRecognitionEventLike = {
	readonly results: ArrayLike<SpeechRecognitionResultLike>;
};

type SpeechRecognitionErrorEventLike = {
	readonly error: string;
};

type SpeechRecognitionLike = {
	lang: string;
	continuous: boolean;
	interimResults: boolean;
	onresult: ((event: SpeechRecognitionEventLike) => void) | null;
	onerror: ((event: SpeechRecognitionErrorEventLike) => void) | null;
	onend: (() => void) | null;
	start: () => void;
	stop: () => void;
	abort: () => void;
};

type SpeechRecognitionConstructor = new () => SpeechRecognitionLike;

export type DictationHandlers = {
	onTranscript: (transcript: string) => void;
	onEnd?: () => void;
	onError?: (error: string) => void;
};

export type DictationSession = {
	start: () => void;
	stop: () => void;
};

function getSpeechRecognitionConstructor(): SpeechRecognitionConstructor | null {
	if (typeof window === "undefined") return null;

	const w = window as Window & {
		SpeechRecognition?: SpeechRecognitionConstructor;
		webkitSpeechRecognition?: SpeechRecognitionConstructor;
	};

	return w.SpeechRecognition ?? w.webkitSpeechRecognition ?? null;
}

export function isSpeechRecognitionSupported(): boolean {
	return getSpeechRecognitionConstructor() !== null;
}

export function createDictationSession(
	handlers: DictationHandlers,
): DictationSession | null {
	const Ctor = getSpeechRecognitionConstructor();
	if (!Ctor) return null;

	const recognition = new Ctor();
	recognition.continuous = false;
	recognition.interimResults = true;
	recognition.lang = navigator.language || "en-US";

	recognition.onresult = (event) => {
		let transcript = "";
		for (let i = 0; i < event.results.length; i += 1) {
			transcript += event.results[i][0].transcript;
		}
		handlers.onTranscript(transcript);
	};

	recognition.onerror = (event) => {
		handlers.onError?.(event.error);
	};

	recognition.onend = () => {
		handlers.onEnd?.();
	};

	return {
		start: () => {
			recognition.start();
		},
		stop: () => {
			recognition.stop();
		},
	};
}
