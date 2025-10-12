import {Command, Plugin, toWidget, Widget, IconTableOfContents, ButtonView, type ModelElement} from "ckeditor5";
import type {ShowModalFunction} from "../component/ModalProvider.tsx";
import {CollectionSelectDialog} from "../component/CollectionSelectDialog.tsx";
import {CollectionOptionsDialog} from "../component/CollectionOptionsDialog.tsx";

class InsertPageCollectionCommand extends Command {
	execute(options: any) {
		const uuid = options?.uuid ?? "";
		this.editor.model.change(writer => {
			const el = writer.createElement("collection", {uuid});
			this.editor.model.insertObject(el);
		});
	}

	refresh() {
		this.isEnabled = true;
	}
}

export class PageCollections extends Plugin {
	static get requires() {
		return [Widget];
	}

	init() {
		this.editor.model.schema.register("collection", {
			isObject: true,
			isBlock: true,
			allowAttributes: ["uuid", "placeholder", "showPublishedAt"],
			allowIn: "$root"
		});
		this.editor.model.schema.addChildCheck((ctx, childRef) => {
			if (childRef.name === "collection" && !ctx.endsWith("$root")) {
				return false;
			}
		});
		this.editor.conversion.for("upcast").elementToElement({
			view: {
				name: "collection",
				attributes: {uuid: true}
			},
			model: (viewEl, {writer}) => {
				const uuid = viewEl.getAttribute("uuid") || "";
				const placeholder = viewEl.getAttribute("placeholder");
				const showPublishedAt = !!viewEl.getAttribute("show-published-at");
				return writer.createElement("collection", {
					uuid,
					placeholder: placeholder ?? "",
					showPublishedAt
				});
			}
		});
		this.editor.conversion.for("dataDowncast").elementToElement({
			model: "collection",
			view: (modelEl, {writer}) => {
				const placeholder = modelEl.getAttribute("placeholder") as string;
				const attrs: Record<string, any> = {
					uuid: modelEl.getAttribute("uuid")
				};
				if (placeholder.length) {
					attrs.placeholder = placeholder;
				}
				if (modelEl.getAttribute("showPublishedAt")) {
					attrs["show-published-at"] = true;
				}
				return writer.createEmptyElement("collection", attrs);
			}
		});
		this.editor.conversion.for("editingDowncast").elementToElement({
			model: "collection",
			view: (modelEl, {writer}) => {
				const container = writer.createContainerElement("div", {
					class: "ck-collection-widget"
				});
				const ui = writer.createUIElement("span", null, domDoc => {
					const rowEl = domDoc.createElement("div");
					rowEl.className = "container";
					const textEl = domDoc.createElement("span");
					textEl.textContent = `Collection ${modelEl.getAttribute("uuid")}`;
					rowEl.appendChild(textEl);
					const buttonEl = domDoc.createElement("button");
					buttonEl.innerText = "Options";
					buttonEl.addEventListener("click", async (evt: Event) => {
						evt.stopPropagation();
						evt.preventDefault();
						await this.editCollectionOptions(modelEl);
					});
					rowEl.appendChild(buttonEl);
					return rowEl;
				});
				writer.insert(writer.createPositionAt(container, 0), ui);
				return toWidget(container, writer, {label: "Collection"});
			}
		});
		this.editor.commands.add("insertCollection", new InsertPageCollectionCommand(this.editor));
		this.editor.ui.componentFactory.add("collection", locale => {
			const button = new ButtonView(locale);
			button.set({
				label: "Insert collection",
				tooltip: true,
				icon: IconTableOfContents
			});
			button.on("execute", async () => {
				const showModal = this.editor.config.get("pageCollections.showModal") as ShowModalFunction | undefined;
				if (!(showModal instanceof Function)) return;
				const collection = await showModal(CollectionSelectDialog);
				if (!collection) return;
				this.editor.execute("insertCollection", {uuid: collection.uuid});
			});
			return button;
		});
	}

	private async editCollectionOptions(modelEl: ModelElement) {
		const showModal = this.editor.config.get("pageCollections.showModal") as ShowModalFunction | undefined;
		if (!(showModal instanceof Function)) return;
		const res = await showModal(CollectionOptionsDialog, {
			options: {
				placeholder: modelEl.getAttribute("placeholder") as string,
				showPublishedAt: modelEl.getAttribute("showPublishedAt") as boolean
			}
		});
		if (res === undefined) return;
		this.editor.model.change(writer => {
			writer.setAttribute("placeholder", res.placeholder, modelEl);
			writer.setAttribute("showPublishedAt", res.showPublishedAt, modelEl);
		});
	}
}
