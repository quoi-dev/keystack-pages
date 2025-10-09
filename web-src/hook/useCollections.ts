import * as api from "../client";
import {type SharedData, useSharedData} from "../component/SharedDataProvider.tsx";

const fetchCollections = async (siteUuid: string): Promise<api.Collection[]> => {
	const res = await api.getCollectionsBySiteUuid({
		path: {site_uuid: siteUuid}
	});
	if (res.error) {
		throw new Error(res.error.error ?? `Error ${res.response.status}`);
	}
	return res.data;
};

export const useCollections = (siteUuid: string): SharedData<api.Collection[]> => {
	return useSharedData(() => fetchCollections(siteUuid), `collections/${siteUuid}`);
};
