/**
 * Notes endpoint functions — part of the removable notes example slice.
 * Delete this file together with `src/lib/notes/` and the notes routes.
 */
import {
	ApiError,
	apiRequest,
	apiRequestVoid,
	expectRecord,
	expectString
} from '#lib/api/client.ts';
import type { CreateNoteRequest } from '#lib/api/generated/CreateNoteRequest.ts';
import type { NoteDto } from '#lib/api/generated/NoteDto.ts';
import type { UpdateNoteRequest } from '#lib/api/generated/UpdateNoteRequest.ts';

/** Shape guard: unknown JSON -> NoteDto, throwing ApiError on mismatch. */
export function parseNoteDto(data: unknown): NoteDto {
	const record = expectRecord(data, 'NoteDto');
	return {
		id: expectString(record, 'id'),
		title: expectString(record, 'title'),
		body: expectString(record, 'body'),
		created_at: expectString(record, 'created_at'),
		updated_at: expectString(record, 'updated_at')
	};
}

function parseNoteList(data: unknown): NoteDto[] {
	if (!Array.isArray(data)) {
		throw new ApiError({
			status: 0,
			code: 'invalid_response',
			title: 'Unexpected response shape: expected array of NoteDto'
		});
	}
	return data.map(parseNoteDto);
}

export function listNotes(): Promise<NoteDto[]> {
	return apiRequest('/api/notes', parseNoteList);
}

export function getNote(id: string): Promise<NoteDto> {
	return apiRequest(`/api/notes/${encodeURIComponent(id)}`, parseNoteDto);
}

export function createNote(input: CreateNoteRequest): Promise<NoteDto> {
	return apiRequest('/api/notes', parseNoteDto, {
		method: 'POST',
		body: JSON.stringify(input)
	});
}

export function updateNote(id: string, input: UpdateNoteRequest): Promise<NoteDto> {
	return apiRequest(`/api/notes/${encodeURIComponent(id)}`, parseNoteDto, {
		method: 'PUT',
		body: JSON.stringify(input)
	});
}

export function deleteNote(id: string): Promise<void> {
	return apiRequestVoid(`/api/notes/${encodeURIComponent(id)}`, { method: 'DELETE' });
}
