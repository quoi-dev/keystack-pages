import {Plugin, type FileLoader, type UploadAdapter, type UploadResponse} from "ckeditor5";
import * as api from "../client";

class ImageUploadAdapter implements UploadAdapter {
	private readonly abortController = new AbortController();

	constructor(private readonly loader: FileLoader) {}

	async upload(): Promise<UploadResponse> {
		const file = await this.loader.file;
		if (file === null) {
			throw new Error("No file to upload provided");
		}
		const res = await api.uploadFile({
			body: {file},
			signal: this.abortController.signal
		});
		if (res.error) {
			throw new Error(res.error.error ?? `Error ${res.response.status}`);
		}
		return {default: res.data.url};
	}

	abort() {
		this.abortController.abort();
	}
}

export class ImageUploaderPlugin extends Plugin {
	init() {
		this.editor.plugins.get("FileRepository").createUploadAdapter = (loader: FileLoader) => {
			return new ImageUploadAdapter(loader);
		};
	}
}
