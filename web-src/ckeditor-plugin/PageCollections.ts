import {Command, Plugin, toWidget, Widget, IconTableOfContents, ButtonView} from "ckeditor5";
import type {ShowModalFunction} from "../component/ModalProvider.tsx";
import {CollectionSelectDialog} from "../component/CollectionSelectDialog.tsx";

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
			allowAttributes: ["uuid"],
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
				return writer.createElement("collection", {uuid});
			}
		});
		this.editor.conversion.for("dataDowncast").elementToElement({
			model: "collection",
			view: (modelEl, {writer}) => {
				return writer.createEmptyElement("collection", {
					uuid: modelEl.getAttribute("uuid") || ""
				});
			}
		});
		this.editor.conversion.for("editingDowncast").elementToElement({
			model: "collection",
			view: (modelEl, {writer}) => {
				const container = writer.createContainerElement("div", {
					class: "ck-collection-widget"
				});
				const ui = writer.createUIElement("span", null, domDoc => {
					const el = domDoc.createElement("span");
					el.textContent = `Collection ${modelEl.getAttribute("uuid")}`;
					return el;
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
}
