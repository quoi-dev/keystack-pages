import {
	ContextualBalloon,
	type Locale,
	type ModelItem,
	type ModelPosition,
	MouseObserver,
	Plugin,
	View
} from "ckeditor5";
import type {LanguageToolCheckReq} from "../client";

declare module "ckeditor5" {
	interface EditorConfig {
		languageTool?: {
			authorization?: string;
			checkUrl?: string;
			checkFn?: (req: LanguageToolCheckReq) => Promise<LanguageToolCheckResp>;
		};
	}
}

interface LanguageToolMatch {
	message: string;
	offset: number;
	length: number;
	replacements?: {value: string}[];
	rule?: {id?: string; description?: string};
}

interface LanguageToolCheckResp {
	matches: LanguageToolMatch[];
}

interface PlainTextMapping {
	start: number;
	stop: number;
	item: ModelItem;
	ignore: boolean;
}

class LanguageToolBalloonView extends View {
	declare text: string;
	private actionsEl: HTMLElement | null = null;
	private replacements: string[] = [];

	constructor(locale?: Locale) {
		super(locale);
		this.set("text", "");
		this.setTemplate({
			tag: "div",
			attributes: {
				class: ["ck", "ck-lt-tooltip"]
			},
			children: [
				{
					text: this.bindTemplate.to("text")
				},
				{
					tag: "div",
					attributes: {
						class: ["ck-lt-actions"]
					}
				}
			]
		});
	}

	render() {
		super.render();
		this.actionsEl = this.element?.querySelector(".ck-lt-actions") ?? null;
		this.setReplacements(this.replacements);
		this.element?.addEventListener("mouseenter", () => {
			this.fire("balloon:enter");
		});
		this.element?.addEventListener("mouseleave", () => {
			this.fire("balloon:leave");
		});
	}

	setReplacements(values: string[]) {
		this.replacements = values;
		if (!this.actionsEl) return;
		this.actionsEl.innerHTML = "";
		for (const value of values) {
			const item = document.createElement("a");
			item.href = "#";
			item.textContent = value;
			item.className = "ck ck-link";
			item.style.display = "block";
			item.addEventListener("click", evt => {
				evt.preventDefault();
				this.fire("apply", {value});
			});
			this.actionsEl.appendChild(item);
		}
	}
}

export class LanguageToolPlugin extends Plugin {
	private balloon!: ContextualBalloon;
	private checkTimeout: number | null = null;
	private seq = 0;
	private markerMatches = new Map<string, LanguageToolMatch>();
	private balloonView!: LanguageToolBalloonView;
	private balloonViewShown = false;
	private curMarkerId: string | null = null;
	private isOverError = false;
	private isOverBalloon = false;
	private hideTimeout: number | null = null;

	static get requires() {
		return [ContextualBalloon];
	}

	init() {
		this.balloon = this.editor.plugins.get(ContextualBalloon);
		this.balloonView = new LanguageToolBalloonView(this.editor.locale);

		this.editor.conversion.for("editingDowncast").markerToHighlight({
			model: "lt",
			view: data => ({
				classes: ["lt-error"],
				attributes: {
					"data-id": data.markerName
				}
			})
		});
		this.editor.editing.view.addObserver(MouseObserver);
		const viewDoc = this.editor.editing.view.document;
		viewDoc.on("mouseover", (_evt, data) => {
			const el = this.findErrorElement(data.target);
			if (!el) return;
			this.isOverError = true;
			const id = el.getAttribute("data-id") as string | undefined;
			if (id === undefined) return;
			const match = this.markerMatches.get(id);
			if (!match) return;
			const domTarget = this.editor.editing.view.domConverter.viewToDom(el);
			if (!(domTarget instanceof HTMLElement)) {
				return;
			}
			this.curMarkerId = id;
			this.showBalloon(match, domTarget);
		});
		viewDoc.on("mouseout", (_evt, data) => {
			const el = this.findErrorElement(data.target);
			if (!el) return;
			this.isOverError = false;
			this.maybeHideBalloonLater();
		});
		this.listenTo(this.balloonView, "balloon:enter", () => {
			this.isOverBalloon = true;
			this.cancelHideBalloon();
		});
		this.listenTo(this.balloonView, "balloon:leave", () => {
			this.isOverBalloon = false;
			this.maybeHideBalloonLater();
		});
		this.listenTo(this.balloonView, "apply", (_evt, data: {value: string}) => {
			if (this.curMarkerId === null) return;
			const marker = this.editor.model.markers.get(this.curMarkerId);
			if (!marker) return;
			const range = marker.getRange();
			this.editor.model.change(writer => {
				writer.removeMarker(marker);
				writer.remove(range);
				writer.insertText(data.value, range.start);
			});
			void this.hideBalloonNow();
			void this.runCheck();
		});

		this.editor.model.document.on("change:data", () => {
			this.scheduleCheck();
		});
		this.editor.model.document.on("blur", () => {
			void this.runCheck();
		});
		void this.runCheck();
	}

	destroy() {
		this.cancelCheck();
		this.hideBalloonNow();
		super.destroy();
	}

	private findErrorElement(node: any): any | null {
		if (!node) return null;
		let cur = node;
		while (cur && cur.is) {
			if (cur.is("element") && cur.hasClass && cur.hasClass("lt-error")) {
				return cur;
			}
			cur = cur.parent;
		}
		return null;
	}

	private showBalloon(match: LanguageToolMatch, target: HTMLElement) {
		this.balloonView.set("text", match.message);
		this.balloonView.setReplacements(match.replacements?.map(item => item.value) ?? []);
		if (!this.balloonViewShown) {
			this.balloon.add({
				view: this.balloonView,
				position: {target}
			});
			this.balloonViewShown = true;
		} else {
			this.balloon.updatePosition({target});
		}
	}

	private maybeHideBalloonLater() {
		this.cancelHideBalloon();
		this.hideTimeout = window.setTimeout(() => {
			this.hideTimeout = null;
			if (!this.isOverError && !this.isOverBalloon) {
				this.hideBalloonNow();
			}
		}, 150);
	}

	private cancelHideBalloon() {
		if (this.hideTimeout !== null) {
			clearTimeout(this.hideTimeout);
			this.hideTimeout = null;
		}
	}

	private hideBalloonNow() {
		this.cancelHideBalloon();
		this.curMarkerId = null;
		if (!this.balloonViewShown) return;
		this.balloon.remove(this.balloonView);
		this.balloonViewShown = false;
	}

	private scheduleCheck() {
		this.cancelCheck();
		this.checkTimeout = setTimeout(() => {
			this.checkTimeout = null;
			void this.runCheck();
		}, 1500);
	}

	private cancelCheck() {
		if (this.checkTimeout === null) return;
		clearTimeout(this.checkTimeout);
		this.checkTimeout = null;
	}

	private isInlineCodeText(item: any): boolean {
		if (!item) {
			return false;
		}
		if (!(item.is && (item.is("$text") || item.is("$textProxy")))) {
			return false;
		}
		return typeof item.hasAttribute === "function" && item.hasAttribute("code");
	}

	private isInsideCodeBlock(item: ModelItem): boolean {
		let p: any = item;
		while (p && p.parent) {
			p = p.parent;
			if (p.is && p.is("element", "codeBlock")) {
				return true;
			}
		}
		return false;
	}

	private getPlainText(): {text: string; mappings: PlainTextMapping[]} {
		const root = this.editor.model.document.getRoot();
		if (!root) return {text: "", mappings: []};
		const chunks: string[] = [];
		const mappings: PlainTextMapping[] = [];
		let cur = 0;
		for (const item of this.editor.model.createRangeIn(root).getItems()) {
			if (item.is("$text") || item.is("$textProxy")) {
				if (this.isInsideCodeBlock(item)) {
					continue;
				}
				const start = cur;
				chunks.push(item.data);
				cur += item.data.length;
				mappings.push({
					start,
					stop: cur,
					item,
					ignore: this.isInlineCodeText(item)
				});
			} else if (item.is("element")) {
				const prevChunk = chunks.length ? chunks[chunks.length - 1] : undefined;
				if (this.editor.model.schema.isBlock(item)) {
					if (prevChunk === " ") {
						chunks[chunks.length - 1] = "\n";
					} else if (prevChunk !== "\n") {
						chunks.push("\n");
						cur++;
					}
				} else {
					if (prevChunk !== " " && prevChunk !== "\n") {
						chunks.push(" ");
						cur++;
					}
				}
			}
		}
		while (chunks.length && (chunks[chunks.length - 1] === "\n" || chunks[chunks.length - 1] === " ")) {
			chunks.pop();
		}
		return {
			text: chunks.join(""),
			mappings
		};
	}

	private mapPlainTextPos(
		mappings: PlainTextMapping[],
		startIndex: number,
		offset: number
	): {next: number; pos?: ModelPosition; mapping?: PlainTextMapping} {
		for (let i = startIndex; i < mappings.length; i++) {
			const mapping = mappings[i];
			if (mapping.stop < offset) continue;
			if (mapping.start <= offset && mapping.stop >= offset) {
				const before = this.editor.model.createPositionBefore(mapping.item);
				const pos = before.getShiftedBy(offset - mapping.start);
				return {next: i, pos, mapping};
			} else {
				return {next: i};
			}
		}
		return {next: mappings.length};
	}

	private clearMatches() {
		this.hideBalloonNow();
		this.markerMatches.clear();
		this.editor.model.change(writer => {
			for (const marker of this.editor.model.markers.getMarkersGroup("lt")) {
				writer.removeMarker(marker);
			}
		});
	}

	private applyMatches(matches: LanguageToolMatch[], mappings: PlainTextMapping[]) {
		this.clearMatches();
		matches.sort((a, b) => a.offset - b.offset);
		this.editor.model.change(writer => {
			let mappingIndex = 0;
			let nextMarkerId = 0;
			for (const match of matches) {
				const mappedStart = this.mapPlainTextPos(mappings, mappingIndex, match.offset);
				mappingIndex = mappedStart.next;
				const mappedEnd = this.mapPlainTextPos(mappings, mappingIndex, match.offset + match.length);
				mappingIndex = mappedEnd.next;
				if (!mappedStart.pos || !mappedEnd.pos) continue;
				if (mappedStart.mapping?.ignore || mappedEnd.mapping?.ignore) continue;
				const range = this.editor.model.createRange(mappedStart.pos, mappedEnd.pos);
				const id = `lt:${nextMarkerId++}`;
				this.markerMatches.set(id, match);
				writer.addMarker(id, {
					range,
					usingOperation: false,
					affectsData: false
				});
			}
		});
	}

	private async callCheckUrl(req: LanguageToolCheckReq): Promise<LanguageToolCheckResp> {
		const authorization = this.editor.config.get("languageTool.authorization");
		const url = this.editor.config.get("languageTool.checkUrl");
		const fn = this.editor.config.get("languageTool.checkFn");
		if (fn) return await fn(req);
		if (url === undefined) {
			throw new Error("Either languageTool.checkUrl or languageTool.checkFn must be set");
		}
		const body = new URLSearchParams();
		for (const key in req) {
			const value = (req as any)[key];
			if (value === undefined) continue;
			body.set(key, value);
		}
		const headers = new Headers([["Content-Type", "application/x-www-form-urlencoded"]]);
		if (authorization !== undefined) {
			headers.set("Authorization", authorization);
		}
		const res = await fetch(url, {
			method: "POST",
			headers,
			body,
			credentials: "omit"
		});
		if (!res.ok) {
			throw new Error(`Error ${res.status}`);
		}
		return await res.json();
	}

	private async runCheck() {
		this.cancelCheck();
		const seq = ++this.seq;
		const {text, mappings} = this.getPlainText();
		try {
			const res = await this.callCheckUrl({
				language: "auto",
				text
			});
			if (seq !== this.seq) return;
			this.applyMatches(res.matches, mappings);
		} catch (err: any) {
			console.error(err);
		}
	}
}
