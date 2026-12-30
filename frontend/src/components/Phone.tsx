import {
  AlarmClock,
  BatteryFull,
  Bell,
  BookOpen,
  CalendarDays,
  ChartNoAxesColumn,
  Clock3,
  CodeXml,
  Database,
  House,
  MapPin,
  Network,
  Signal,
  Sun,
  UserRound,
  Wifi,
} from "lucide-react";
import { motion } from "motion/react";
import { enter } from "../animations";
import type { ReactNode } from "react";

const lectures = [
  [Database, "Database Systems", "11:30 AM", "Lab 3"],
  [Network, "Computer Networks", "01:30 PM", "Room 105"],
  [ChartNoAxesColumn, "Discrete Maths", "03:00 PM", "Room 302"],
] as const;
export function Schedule() {
  return (
    <div className="schedule">
      <div className="flex justify-between items-center">
        <b>Today’s schedule</b>
        <small>View all</small>
      </div>
      {lectures.map(([Icon, name, time, room]) => (
        <div className="lesson" key={name}>
          <i>
            <Icon />
          </i>
          <span>
            {name}
            <small>{room}</small>
          </span>
          <small>{time}</small>
        </div>
      ))}
    </div>
  );
}
export function Lecture() {
  return (
    <div className="lecture">
      <strong>
        <Clock3 /> Up next
      </strong>
      <b>Data Structures</b>
      <div>10:00 AM – 11:00 AM</div>
      <div>
        <MapPin /> Room 204, Block A
      </div>
    </div>
  );
}
export function Phone({ children }: { children?: ReactNode }) {
  return (
    <div className="phone" aria-hidden="true">
      <div className="screen">
        <div className="status">
          9:41 <span />
          <Signal />
          <Wifi />
          <BatteryFull />
        </div>
        <div className="flex items-center justify-between">
          <div className="logo">
            <img src="/buzz.webp" alt="" />
          </div>
          <Bell />
        </div>
        {children || (
          <>
            <div className="morning">
              Good morning, Aarav <Sun />
            </div>
            <p>Monday, 12 August</p>
            <Lecture />
            <Schedule />
          </>
        )}
        <div className="dock">
          {[House, CalendarDays, BookOpen, UserRound].map((Icon, i) => (
            <div key={i}>
              <Icon />
              {["Home", "Schedule", "Subjects", "Profile"][i]}
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
export function Visual() {
  return (
    <motion.div
      className="visual"
      aria-label="Product preview with illustrative class times and rooms"
      role="img"
      {...enter}
      transition={{ duration: 0.8 }}
    >
      <div className="campus" />
      <div className="device">
        <Phone />
      </div>
      <div className="float room">
        <i>
          <MapPin />
        </i>
        <div>
          <small>Classroom</small>Room 204 <span>·</span> Block A
        </div>
      </div>
      <div className="float next">
        <i>
          <AlarmClock />
        </i>
        <div>
          <small>Next class in 19 min</small>Data Structures
        </div>
      </div>
      <svg
        className="plane"
        viewBox="0 0 187 114"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <path
          strokeDasharray="5 6"
          d="M2 111C60 108 103 54 65 56S53 126 139 35"
        />
        <path
          strokeWidth="2.4"
          fill="#ffead6"
          d="M121 25L182 4L158 57L148 35L121 25Z"
        />
        <path strokeWidth="2.4" d="M148 35L182 4M148 35L143 51L154 44" />
      </svg>
    </motion.div>
  );
}
export function Subjects() {
  return (
    <div className="subjects">
      {[CodeXml, Database, Network].map((Icon, i) => (
        <div key={i}>
          <Icon />
          {lectures[i][1]}
        </div>
      ))}
    </div>
  );
}
