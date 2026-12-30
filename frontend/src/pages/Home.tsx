import { motion, useScroll, useMotionValueEvent } from "motion/react";
import { useImperativeHandle, useRef, useState } from "react";
import { Link } from "react-router-dom";
import {
  ArrowUpRight,
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  BookOpen,
  Building2,
  Check,
  GraduationCap,
  MapPin,
  Megaphone,
  Play,
  UserRound,
  University,
} from "lucide-react";
import { Header, links, anchor } from "../layouts/Header";
import { Logo, Start, Label } from "../components/UI";
import {
  Visual,
  Phone,
  Schedule,
  Subjects,
  Lecture,
} from "../components/Phone";
import { enter, reveal } from "../animations";

const journey = [
  "Create your account",
  "Find your college",
  "Choose a department and program",
  "Review and confirm enrollment",
  "Pick a semester and section",
];
const scenes = [
  [
    "Meet BUZZ",
    "Start with your name, email and a password.",
    "Student account",
    "Aarav Sharma",
    "aarav@example.com",
  ],
  [
    "Find your college",
    "Search the college directory, then explore the departments on your campus.",
    "Select college",
    "City College of Engineering",
    "University College",
  ],
  [
    "Your academic profile",
    "Choose your program and review your roll numbers before you enroll.",
    "Academic profile",
    "Computer Science",
    "B.Tech · Batch 2025",
  ],
  [
    "Subjects",
    "A preview of how you’ll find the subjects for your semester.",
    "My subjects",
  ],
  [
    "Timetable",
    "A preview of the day ahead, from the first lecture to the last lab.",
    "Monday, 12 August",
  ],
  [
    "Classrooms",
    "Browse available sections today. Room reminders are a preview.",
    "My classroom",
    "Semester 3",
    "Section A",
  ],
];
function Tour({
  tourControl,
}: {
  tourControl: React.RefObject<((i: number) => void) | null>;
}) {
  const ref = useRef(null);
  const [index, setIndex] = useState(0);
  const { scrollYProgress } = useScroll({
    target: ref,
    offset: ["start start", "end end"],
  });
  useMotionValueEvent(scrollYProgress, "change", (p) => {
    if (
      matchMedia(
        "(min-width: 801px) and (min-height: 680px) and (prefers-reduced-motion: no-preference)",
      ).matches
    )
      setIndex(Math.min(5, Math.floor(p * 6)));
  });
  const [name, description, title, ...details] = scenes[index];
  function go(i: number) {
    const area = document.getElementById("tour")!;
    if (
      matchMedia(
        "(min-width: 801px) and (min-height: 680px) and (prefers-reduced-motion: no-preference)",
      ).matches
    )
      window.scrollTo({
        top:
          area.offsetTop + ((area.offsetHeight - innerHeight) * (i + 0.5)) / 6,
        behavior: "instant",
      });
    setIndex(i);
  }
  useImperativeHandle(tourControl, () => (i) => {
    document
      .querySelector<HTMLButtonElement>(".tour .circle")
      ?.focus({ preventScroll: true });
    document.getElementById("tour")?.scrollIntoView({ behavior: "instant" });
    go(i);
  });
  return (
    <section id="tour" ref={ref}>
      <div className="tour wrap">
        <div>
          <Label>Product preview · 0{index + 1} / 06</Label>
          <motion.div
            key={name}
            {...enter}
            className="caption"
            aria-live="polite"
          >
            <h2>{name}</h2>
            <p>{description}</p>
          </motion.div>
          <div className="flex items-center gap-3">
            <button
              className="circle"
              aria-label="Previous preview"
              onClick={() => go((index + 5) % 6)}
            >
              <ArrowLeft />
            </button>
            <button
              className="circle"
              aria-label="Next preview"
              onClick={() => go((index + 1) % 6)}
            >
              <ArrowRight />
            </button>
          </div>
        </div>
        <Phone>
          <motion.div key={title} {...enter} className="demo">
            <b>{title}</b>
            {index === 3 ? (
              <Subjects />
            ) : index === 4 ? (
              <>
                <Lecture />
                <Schedule />
              </>
            ) : (
              <>
                {index === 5 ? (
                  <Lecture />
                ) : index === 1 ? (
                  <University />
                ) : (
                  <GraduationCap />
                )}
                {details.map((d) => (
                  <div className="demoLine" key={d}>
                    {d}
                  </div>
                ))}
                <div className="demoDone">
                  <Check />
                  {index === 5 ? "Preview" : "Continue"}
                </div>
              </>
            )}
          </motion.div>
        </Phone>
        <div className="steps">
          {scenes.map(([label], i) => (
            <button
              key={label}
              aria-pressed={index === i}
              onClick={() => go(i)}
            >
              0{i + 1} <span>{label}</span>
            </button>
          ))}
        </div>
      </div>
    </section>
  );
}
const features = [
  ["Academic profile", "Keep your program, department and batch together."],
  ["Smart timetable", "See what’s coming up between lectures and labs."],
  ["Subjects", "Find your semester’s courses in one list."],
  ["Classrooms", "Explore sections by semester. Membership isn’t saved yet."],
  ["College directory", "Search for your college and its programs."],
  ["Campus notices", "Catch department updates before you head out."],
];
function Features({ preview }: { preview: (scene: number) => void }) {
  return (
    <section className="wrap section" id="features">
      <Label>Features</Label>
      <h2>Campus essentials.</h2>
      <div className="bento">
        {features.map(([name, copy], i) => (
          <motion.article key={name} {...reveal}>
            {i < 5 && (
              <button
                className="jump"
                aria-label={"Preview " + name}
                onClick={() => preview([2, 4, 3, 5, 1][i])}
              >
                <ArrowUpRight size={18} />
              </button>
            )}
            <small>
              {
                [
                  "Available",
                  "Preview",
                  "Preview",
                  "Section lookup",
                  "Available",
                  "Preview",
                ][i]
              }
            </small>
            <h3>{name}</h3>
            <p>{copy}</p>
            <div className="featureArt">
              {
                [
                  <div className="identity">
                    <GraduationCap />
                    Aarav Sharma<small>B.Tech · Computer Science</small>
                  </div>,
                  <Schedule />,
                  <Subjects />,
                  <div className="roomArt">
                    <MapPin /> Semester 3 &nbsp; / &nbsp; Section A
                  </div>,
                  <div className="collegeArt" />,
                  <div className="notice">
                    <Megaphone /> Seminar <span>Tomorrow · 2 PM</span>
                  </div>,
                ][i]
              }
            </div>
          </motion.article>
        ))}
      </div>
    </section>
  );
}
export function Home() {
  const tourControl = useRef<((i: number) => void) | null>(null);
  return (
    <>
      <Header />
      <main>
        <section id="home" className="hero">
          <div className="wrap heroInner">
            <div className="intro">
              {[
                <Label>Your personal campus assistant</Label>,
                <h1>
                  Your campus.
                  <br />
                  All in{" "}
                  <em>
                    one place.
                    <svg viewBox="0 0 370 24" fill="none">
                      <path
                        d="M4 19 Q170 -5 365 15 Q200 7 5 23Z"
                        fill="currentColor"
                      />
                    </svg>
                  </em>
                </h1>,
                <p>
                  BUZZ brings your schedule, subjects and classroom details
                  together, so you’re always ready for what’s next.
                </p>,
                <div className="heroButtons">
                  <Start />
                  <a className="btn secondary" href="#tour">
                    <Play size={16} fill="currentColor" /> Explore BUZZ
                  </a>
                </div>,
              ].map((el, i) => (
                <motion.div
                  key={i}
                  {...enter}
                  transition={{ ...enter.transition, delay: i * 0.1 }}
                >
                  {el}
                </motion.div>
              ))}
            </div>
            <Visual />
            <a className="scrollHint" href="#tour">
              <ArrowDown size={16} /> Scroll to explore
            </a>
          </div>
        </section>
        <Tour tourControl={tourControl} />
        <Features preview={(i) => tourControl.current?.(i)} />
        <section id="how-it-works" className="section dark">
          <div className="wrap">
            <Label>How it works</Label>
            <h2>From sign-up to section.</h2>
            <ol>
              <motion.li
                aria-hidden="true"
                className="track"
                initial={{ scaleX: 0 }}
                whileInView={{ scaleX: 1 }}
                transition={{ duration: 1.3 }}
              />
              {journey.map((step, i) => {
                const Icon = [
                  UserRound,
                  University,
                  BookOpen,
                  GraduationCap,
                  Building2,
                ][i];
                return (
                  <motion.li
                    key={step}
                    {...reveal}
                    transition={{ delay: i * 0.14 }}
                  >
                    <i>
                      <Icon />
                    </i>
                    <small>0{i + 1}</small>
                    {step}
                  </motion.li>
                );
              })}
            </ol>
            <p>
              Section selection stays in this tab until classroom membership is
              available.
            </p>
          </div>
        </section>
        <motion.section {...reveal} className="wrap section about" id="about">
          <div>
            <Label>About BUZZ</Label>
            <h2>
              Less time asking
              <br />
              “Which room?”
            </h2>
          </div>
          <p>
            A timetable buried in a class group. A last-minute room change on
            the notice board. A new PDF for every semester. We’re building BUZZ
            so students across India can find the details they need in one
            place, starting with their academic profile.
          </p>
        </motion.section>
        <section className="cta">
          <div className="wrap">
            <h2>Start with your college.</h2>
            <Start />
          </div>
        </section>
      </main>
      <footer className="wrap">
        <Logo />
        {links.map((name) => (
          <a key={name} href={"#" + anchor(name)}>
            {name}
          </a>
        ))}
        <Link to="/login">Login</Link>
        <Link to="/register">Register</Link>
        <small>© {new Date().getFullYear()} BUZZ</small>
      </footer>
    </>
  );
}
