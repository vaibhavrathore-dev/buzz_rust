import { useQuery } from "@tanstack/react-query";
import type { Academic } from "../types";
import { api } from "../api/client";
export function useChoices(step: number, record: Academic) {
  const { college, department, enrollment, semester } = record;
  const colleges = useQuery({
    queryKey: ["colleges"],
    enabled: step === 1,
    queryFn: ({ signal }) => api.colleges(signal),
  });
  const departments = useQuery({
    queryKey: ["departments", college?.id],
    enabled: step === 2 && !!college,
    queryFn: ({ signal }) => api.departments(college!.id, signal),
  });
  const programs = useQuery({
    queryKey: ["programs", department?.id],
    enabled: step === 3 && !!department,
    queryFn: ({ signal }) => api.programs(department!.id, signal),
  });
  const sections = useQuery({
    queryKey: ["sections", enrollment, semester],
    enabled: step === 5 && !!semester && !!enrollment,
    queryFn: ({ signal }) => api.sections(enrollment!, semester!, signal),
  });
  return { colleges, departments, programs, sections };
}
