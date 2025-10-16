import React from "react";

interface DateTimeViewProps {
	value?: string | number | Date | null;
	render?: (formatted: string) => React.ReactElement;
}

export const DateTimeView: React.FC<DateTimeViewProps> = ({value, render}) => {
	if (value === undefined || value === null) {
		return render ? render("") : null;
	}
	const text = new Date(value).toLocaleString();
	if (render) {
		return render(text);
	}
	return <span className="date-time">{text}</span>;
};
