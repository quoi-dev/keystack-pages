import {
	addListToDropdown,
	Collection,
	Command,
	createDropdown,
	IconPageBreak,
	Plugin,
	toWidget,
	Widget,
	type ListDropdownItemDefinition,
	UIModel
} from "ckeditor5";

export type ReadMoreMode = "join" | "split";

class InsertReadMoreCommand extends Command {
	private exists(): boolean {
		for (const child of this.editor.model.document.getRoot()?.getChildren() ?? []) {
			if (!child.is("element", "read-more")) continue;
			return true;
		}
		return false;
	}

	execute(options: {mode?: ReadMoreMode} = {}) {
		console.log(options);
		if (this.exists()) return;
		const mode = options.mode ?? "join";
		this.editor.model.change(writer => {
			const el = writer.createElement("read-more", {mode});
			this.editor.model.insertObject(el);
		});
	}

	refresh() {
		this.isEnabled = !this.exists();
	}
}

export class ReadMorePlugin extends Plugin {
	static get requires() {
		return [Widget];
	}

	init() {
		this.editor.model.schema.register("read-more", {
			isObject: true,
			isBlock: true,
			allowAttributes: ["mode"],
			allowIn: "$root"
		});
		this.editor.model.schema.addChildCheck((ctx, childRef) => {
			if (childRef.name === "read-more" && !ctx.endsWith("$root")) {
				return false;
			}
		});
		this.editor.conversion.for("upcast").elementToElement({
			view: {
				name: "read-more",
				attributes: {mode: true}
			},
			model: (viewEl, {writer}) => {
				const mode = viewEl.getAttribute("mode") ?? "join";
				return writer.createElement("read-more", {mode});
			}
		});
		this.editor.conversion.for("dataDowncast").elementToElement({
			model: "read-more",
			view: (modelEl, {writer}) => {
				const mode = modelEl.getAttribute("mode") ?? "join";
				return writer.createEmptyElement("read-more", {mode});
			}
		});
		this.editor.conversion.for("editingDowncast").elementToElement({
			model: "read-more",
			view: (modelEl, {writer}) => {
				const mode = (modelEl.getAttribute("mode") as string | undefined) ?? "join";
				const container = writer.createContainerElement("div", {
					class: "ck-read-more-widget",
					style: mode === "split" ? "clear: both" : ""
				});
				const ui = writer.createUIElement("span", null, domDoc => {
					const el = domDoc.createElement("span");
					el.innerText = `Read more (${mode})`;
					return el;
				});
				writer.insert(writer.createPositionAt(container, 0), ui);
				return toWidget(container, writer, {label: "Read more"});
			}
		});
		this.editor.commands.add("insertReadMore", new InsertReadMoreCommand(this.editor));
		this.editor.ui.componentFactory.add("readMore", locale => {
			const dropdown = createDropdown(locale);
			dropdown.buttonView.set({
				label: "Insert Read more",
				tooltip: true,
				icon: IconPageBreak
			});
			const items = new Collection<ListDropdownItemDefinition>();
			items.add({
				type: "button",
				model: new UIModel({
					label: "Read more (join)",
					withText: true,
					commandValue: "join"
				})
			});
			items.add({
				type: "button",
				model: new UIModel({
					label: "Read more (split)",
					withText: true,
					commandValue: "split"
				})
			});
			addListToDropdown(dropdown, items);
			const command = this.editor.commands.get("insertReadMore");
			if (command) {
				dropdown.bind("isEnabled").to(command, "isEnabled");
			}
			dropdown.on("execute", evt => {
				const mode = (evt.source as any)?.commandValue ?? "";
				if (mode) {
					this.editor.execute("insertReadMore", {mode});
				}
			});
			return dropdown;
		});
	}
}
