import {type Control, type FieldPath, type FieldValues, useController} from "react-hook-form";
import * as api from "../client";
import React, {useCallback} from "react";
import {useShowModal} from "./ModalProvider.tsx";
import {CollectionSelectDialog} from "./CollectionSelectDialog.tsx";

export interface CollectionMultiSelectProps<T extends FieldValues> {
	control: Control<T>;
	name: FieldPath<T>;
	id?: string;
	disabled?: boolean;
}

export const CollectionMultiSelect = <T extends FieldValues>({
	control,
	name,
	id,
	disabled
}: CollectionMultiSelectProps<T>) => {
	const showModal = useShowModal();
	const {field} = useController({control, name});
	const items = (field.value ?? []) as api.CollectionRef[];

	const handleAddClick = useCallback(async () => {
		if (disabled) return;
		const collection = await showModal(CollectionSelectDialog);
		if (collection !== undefined) {
			if (!items.some(item => item.uuid === collection.uuid)) {
				field.onChange([...items, {uuid: collection.uuid, name: collection.name}]);
			}
		}
		field.onBlur();
	}, [disabled, field, items]);

	const handleDeleteClick = useCallback(
		(evt: React.MouseEvent<HTMLElement>) => {
			if (disabled) return;
			const uuid = evt.currentTarget.dataset.uuid;
			if (uuid === undefined) return;
			field.onChange(items.filter(item => item.uuid !== uuid));
			field.onBlur();
		},
		[field, items, disabled]
	);

	return (
		<>
			<div className="collection-multi-select">
				<div className="items">
					{items.map(item => (
						<div key={item.uuid} className="item">
							<div>{item.name}</div>
							<div data-uuid={item.uuid} className="clickable" onClick={handleDeleteClick}>
								&times;
							</div>
						</div>
					))}
				</div>
				<button id={id} type="button" disabled={disabled} onClick={handleAddClick}>
					Add
				</button>
			</div>
		</>
	);
};
