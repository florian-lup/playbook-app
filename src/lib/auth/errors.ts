export function errorMessage(error: unknown, fallback: string): string {
	if (typeof error === "string" && error.length > 0) return error;
	if (error instanceof Error && error.message) return error.message;
	if (
		error &&
		typeof error === "object" &&
		"message" in error &&
		typeof (error as { message: unknown }).message === "string"
	) {
		const message = (error as { message: string }).message;
		if (message.length > 0) return message;
	}
	return fallback;
}
