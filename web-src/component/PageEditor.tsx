import React, {useCallback, useRef, useState} from "react";
import {useController, type Control, type FieldValues, type Path} from "react-hook-form";
import * as api from "../client";

interface PageEditorProps<TFieldValues extends FieldValues> {
	control: Control<TFieldValues>;
	name: Path<TFieldValues>;
	id?: string;
	className?: string;
	rows?: number;
	disabled?: boolean;
}

export const PageEditor = <TFieldValues extends FieldValues>({
	control,
	name,
	id,
	className,
	rows,
	disabled
}: PageEditorProps<TFieldValues>) => {
	const {field} = useController({control, name});
	const ref = useRef<HTMLTextAreaElement | null>(null);
	const [uploading, setUploading] = useState(false);

	const handleRef = useCallback(
		(node: HTMLTextAreaElement | null) => {
			ref.current = node;
			field.ref(node);
		},
		[field]
	);

	const handleChange = useCallback(
		(evt: React.ChangeEvent<HTMLTextAreaElement>) => {
			field.onChange(evt.target.value);
		},
		[field]
	);

	const insertTextAtCursor = useCallback(
		(text: string) => {
			const textarea = ref.current;
			const currentValue = textarea?.value ?? field.value ?? "";
			const selectionStart = textarea?.selectionStart ?? currentValue.length;
			const selectionEnd = textarea?.selectionEnd ?? currentValue.length;
			const nextValue = currentValue.slice(0, selectionStart) + text + currentValue.slice(selectionEnd);
			field.onChange(nextValue);
			requestAnimationFrame(() => {
				if (textarea !== null) {
					const cursor = selectionStart + text.length;
					textarea.selectionStart = cursor;
					textarea.selectionEnd = cursor;
					textarea.focus();
				}
			});
		},
		[field]
	);

	const uploadAndInsertImage = useCallback(
		async (file: File) => {
			if (!file.type.startsWith("image/")) {
				return;
			}
			try {
				setUploading(true);
				const res = await api.uploadFile({
					body: {file}
				});
				if (res.error) {
					console.error(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				insertTextAtCursor(`<img src="${encodeURI(res.data.url)}">`);
			} catch (err) {
				console.error(err);
			} finally {
				setUploading(false);
			}
		},
		[insertTextAtCursor]
	);

	const handlePaste = useCallback(
		(evt: React.ClipboardEvent<HTMLTextAreaElement>) => {
			const items = evt.clipboardData.items;
			for (let index = 0; index < items.length; index += 1) {
				const item = items[index];
				if (item.kind === "file" && item.type.startsWith("image/")) {
					const file = item.getAsFile();
					if (file !== null) {
						evt.preventDefault();
						void uploadAndInsertImage(file);
					}
					return;
				}
			}
		},
		[uploadAndInsertImage]
	);

	const handleDrop = useCallback(
		(evt: React.DragEvent<HTMLTextAreaElement>) => {
			evt.preventDefault();
			const files = evt.dataTransfer.files;
			for (let index = 0; index < files.length; index += 1) {
				const file = files[index];
				if (file.type.startsWith("image/")) {
					void uploadAndInsertImage(file);
					return;
				}
			}
		},
		[uploadAndInsertImage]
	);

	const handleDragOver = useCallback((evt: React.DragEvent<HTMLTextAreaElement>) => {
		evt.preventDefault();
	}, []);

	return (
		<textarea
			id={id}
			name={field.name}
			className={className}
			rows={rows}
			disabled={disabled || uploading}
			value={field.value ?? ""}
			onChange={handleChange}
			onBlur={field.onBlur}
			onPaste={handlePaste}
			onDrop={handleDrop}
			onDragOver={handleDragOver}
			ref={handleRef}
		/>
	);
};
