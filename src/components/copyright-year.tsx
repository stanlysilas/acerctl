"use client";

import { useEffect, useState } from "react";

export default function CopyrightYear({
  startYear = 2026,
}: {
  startYear?: number;
}) {
  const [year, setYear] = useState(startYear);

  useEffect(() => {
    const current = new Date().getFullYear();
    if (current > startYear) setYear(current);
  }, [startYear]);

  return <>{year > startYear ? `${startYear}–${year}` : year}</>;
}
