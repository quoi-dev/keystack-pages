import * as api from "../client";
import {type SharedData, useSharedData} from "../component/SharedDataProvider.tsx";

const fetchSites = async (): Promise<api.Site[]> => {
	const res = await api.getAllSites({});
	if (res.error) {
		throw new Error(res.error.error ?? `Error ${res.response.status}`);
	}
	return res.data;
};

export const useSites = (): SharedData<api.Site[]> => {
	return useSharedData(fetchSites);
};
