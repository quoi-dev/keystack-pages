import {
	Command,
	Plugin,
	toWidget,
	Widget,
	IconTableOfContents,
	ButtonView,
	type ModelElement,
	type Editor
} from "ckeditor5";
import * as api from "../client";
import type {ShowModalFunction} from "../component/ModalProvider.tsx";
import {CollectionSelectDialog} from "../component/CollectionSelectDialog.tsx";
import {CollectionOptionsDialog} from "../component/CollectionOptionsDialog.tsx";
import {Observable, Subscription} from "rxjs";

declare module "ckeditor5" {
	interface EditorConfig {
		collections?: {
			showModal: ShowModalFunction;
			getCollections: () => Observable<api.Collection[]>;
		};
	}
}

class InsertCollectionCommand extends Command {
	execute(options: any) {
		const uuid = options?.uuid ?? "";
		this.editor.model.change(writer => {
			const el = writer.createElement("collection", {
				uuid,
				placeholder: "",
				showPublishedAt: false,
				showTeasers: false,
				pageSize: 20,
				paginationId: this.generatePaginationId()
			});
			this.editor.model.insertObject(el);
		});
	}

	refresh() {
		this.isEnabled = true;
	}

	private generatePaginationId(): number {
		return generatePaginationId(this.editor);
	}
}

export class CollectionsPlugin extends Plugin {
	private showModal!: ShowModalFunction;
	private collectionsSubscription!: Subscription;
	private collections: api.Collection[] | undefined = undefined;

	static get requires() {
		return [Widget];
	}

	init() {
		const showModal = this.editor.config.get("collections.showModal");
		if (!showModal) {
			throw new Error("missing showModal");
		}
		this.showModal = showModal;
		const getCollections = this.editor.config.get("collections.getCollections");
		if (!getCollections) {
			throw new Error("missing getCollections");
		}
		this.collectionsSubscription = getCollections().subscribe({
			next: this.setCollections.bind(this),
			error: error => console.error(error)
		});

		this.editor.model.schema.register("collection", {
			isObject: true,
			isBlock: true,
			allowAttributes: ["uuid", "placeholder", "showPublishedAt", "showTeasers", "pageSize", "paginationId"],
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
				const uuid = viewEl.getAttribute("uuid") ?? "";
				const placeholder = viewEl.getAttribute("placeholder") ?? "";
				const showPublishedAt = !!viewEl.getAttribute("show-published-at");
				const showTeasers = !!viewEl.getAttribute("show-teasers");
				const pageSize = parseInt(viewEl.getAttribute("page-size") ?? "-1");
				const paginationId = parseInt(viewEl.getAttribute("pagination-id") ?? "-1");
				return writer.createElement("collection", {
					uuid,
					placeholder,
					showPublishedAt,
					showTeasers,
					pageSize: !isNaN(pageSize) ? pageSize : -1,
					paginationId: !isNaN(paginationId) ? paginationId : -1
				});
			}
		});
		this.editor.conversion.for("dataDowncast").elementToElement({
			model: "collection",
			view: (modelEl, {writer}) => {
				const placeholder = modelEl.getAttribute("placeholder") as string;
				const pageSize = modelEl.getAttribute("pageSize") as number;
				const paginationId = modelEl.getAttribute("paginationId") as number;
				const attrs: Record<string, any> = {
					uuid: modelEl.getAttribute("uuid")
				};
				if (placeholder.length) {
					attrs.placeholder = placeholder;
				}
				if (modelEl.getAttribute("showPublishedAt")) {
					attrs["show-published-at"] = true;
				}
				if (modelEl.getAttribute("showTeasers")) {
					attrs["show-teasers"] = true;
				}
				if (pageSize > 0) {
					attrs["page-size"] = pageSize;
				}
				if (paginationId >= 0) {
					attrs["pagination-id"] = paginationId;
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
					const uuid = modelEl.getAttribute("uuid") as string;
					const collection = this.collections?.find(collection => collection.uuid === uuid);
					const rowEl = domDoc.createElement("div");
					rowEl.className = "container";
					const labelEl = domDoc.createElement("span");
					labelEl.appendChild(domDoc.createTextNode("Collection "));
					const nameEl = domDoc.createElement("strong");
					nameEl.textContent = collection?.name ?? uuid;
					labelEl.appendChild(nameEl);
					rowEl.appendChild(labelEl);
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
		this.editor.commands.add("insertCollection", new InsertCollectionCommand(this.editor));
		this.editor.ui.componentFactory.add("collection", locale => {
			const button = new ButtonView(locale);
			button.set({
				label: "Insert collection",
				tooltip: true,
				icon: IconTableOfContents
			});
			button.on("execute", async () => {
				const collection = await this.showModal(CollectionSelectDialog);
				if (!collection) return;
				this.editor.execute("insertCollection", {uuid: collection.uuid});
			});
			return button;
		});
	}

	destroy() {
		this.collectionsSubscription.unsubscribe();
		super.destroy();
	}

	private async editCollectionOptions(modelEl: ModelElement) {
		const res = await this.showModal(CollectionOptionsDialog, {
			options: {
				placeholder: modelEl.getAttribute("placeholder") as string,
				showPublishedAt: modelEl.getAttribute("showPublishedAt") as boolean,
				showTeasers: modelEl.getAttribute("showTeasers") as boolean,
				pageSize: modelEl.getAttribute("pageSize") as number
			}
		});
		if (res === undefined) return;
		this.editor.model.change(writer => {
			writer.setAttribute("placeholder", res.placeholder, modelEl);
			writer.setAttribute("showPublishedAt", res.showPublishedAt, modelEl);
			writer.setAttribute("showTeasers", res.showTeasers, modelEl);
			writer.setAttribute("pageSize", res.pageSize, modelEl);

			if (res.pageSize > 0) {
				if ((modelEl.getAttribute("paginationId") as number) < 0) {
					const id = this.generatePaginationId();
					writer.setAttribute("paginationId", id, modelEl);
				}
			} else {
				writer.setAttribute("paginationId", -1, modelEl);
			}
		});
	}

	private setCollections(collections: api.Collection[]) {
		this.collections = collections;

		const root = this.editor.model.document.getRoot();
		if (!root) return;
		for (const item of this.editor.model.createRangeIn(root).getItems()) {
			if (!item.is("element", "collection")) continue;
			this.editor.editing.reconvertItem(item);
		}
	}

	private generatePaginationId(): number {
		return generatePaginationId(this.editor);
	}
}

const generatePaginationId = (editor: Editor): number => {
	const usedIds = new Set<number>();
	for (const item of editor.model.document.getRoot()?.getChildren() ?? []) {
		if (!item.is("element", "collection")) continue;
		const id = item.getAttribute("paginationId") as number;
		if (id < 0) continue;
		usedIds.add(id);
	}
	let id = 0;
	while (usedIds.has(id)) {
		id++;
	}
	return id;
};
