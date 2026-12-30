export type Profile = { id: string; username: string; email: string };
export type Credentials = { email: string; password: string };
export type Registration = Credentials & {
  username: string;
  full_name: string;
  role: "student";
};
export type Department = { id: number; name: string };
export type College = Department & {
  abbreviation: string;
  location: string;
  accreditation: string;
  category: string;
};
export type Program = {
  id: number;
  program_name: string;
  abbreviation: string;
  total_semesters: number;
  total_duration_months: number;
};
export type Section = { section_id: number; section_name: string };
export type Enrollment = {
  student_id: string;
  program_id: number;
  college_d_id: number;
  batch_year: number;
  college_roll_no: string;
  uni_roll_no: string;
};
export type Academic = {
  college?: College;
  department?: Department;
  program?: Program;
  year?: string;
  roll?: string;
  uni?: string;
  enrollment?: number;
  semester?: number;
  section?: Section;
};
