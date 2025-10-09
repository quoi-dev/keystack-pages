import {
	Command,
	Plugin,
	toWidget,
	Widget,
	IconTableOfContents,
	createDropdown,
	Collection,
	addListToDropdown,
	type ListDropdownItemDefinition,
	UIModel
} from "ckeditor5";
import * as api from "../client";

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
			const dropdown = createDropdown(locale);
			dropdown.buttonView.set({
				label: "Insert collection",
				tooltip: true,
				icon: IconTableOfContents
			});
			const items = new Collection<ListDropdownItemDefinition>();
			addListToDropdown(dropdown, items);
			dropdown.on("change:isOpen", (_evt, _name, isOpen) => {
				if (!isOpen) return;
				const getter = this.editor.config.get("pageCollections.getCollections") as
					| (() => api.Collection[] | undefined)
					| undefined;
				if (!(getter instanceof Function)) return;
				const collections = getter();
				items.clear();
				for (const collection of collections ?? []) {
					const model = new UIModel({
						label: collection.name,
						withText: true,
						commandValue: collection.uuid
					});
					items.add({type: "button", model});
				}
			});
			dropdown.on("execute", evt => {
				const uuid = (evt.source as any)?.commandValue || "";
				if (uuid) {
					this.editor.execute("insertCollection", {uuid});
				}
			});
			return dropdown;
		});
	}
}
