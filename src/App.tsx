import { useEffect, useRef, useState } from "react"
import "./App.css"
import { invoke } from "@tauri-apps/api/core"
import { animate, AnimatePresence, motion, useMotionValue, useTransform } from "motion/react"
import { listen } from "@tauri-apps/api/event"

type AppNotification = { id: number; app: string; appId: string; title: string; body: string; icon: string | null }
type View = "hidden" | "logo" | "notification" | "music" | "minified"

const shapes = {
  hidden: { width: 36, height: 0, radius: 14, padding: 6, icon: 24 },
  logo: { width: 36, height: 36, radius: 14, padding: 6, icon: 24 },
  notification: { width: 320, height: 56, radius: 20, padding: 10, icon: 36 },
  music: { width: 320, height: 56, radius: 20, padding: 10, icon: 36 },
  minified: { width: 160, height: 36, radius: 14, padding: 6, icon: 24 },
} satisfies Record<View, object>

const grow = {
  width: { type: "spring", visualDuration: 0.34, bounce: 0.32 },
  height: { type: "spring", visualDuration: 0.38, bounce: 0.48 },
  icon: { type: "spring", visualDuration: 0.36, bounce: 0.42, delay: 0.03 },
} as const

const shrinkSpring = { type: "spring", visualDuration: 0.3, bounce: 0.15 } as const
const shrink = { width: shrinkSpring, height: shrinkSpring, icon: shrinkSpring }
const hideSpring = { type: "spring", visualDuration: 0.25, bounce: 0 } as const
const hide = { width: hideSpring, height: hideSpring, icon: hideSpring }

const WINDOW_WIDTH = 600
const STAGE_HEIGHT = 96

export default function App() {
  const [view, setView] = useState<View>("hidden")
  const [notification, setNotification] = useState<AppNotification | null>(null)
  let timers = useRef<number[]>([]) // contadores de la animacion, para cancelarlos si el usuario interactua
  let previousView = useRef<View>("hidden")

  const queue = useRef<AppNotification[]>([])
  const busy = useRef(false)

  const width = useMotionValue(shapes.hidden.width)
  const height = useMotionValue(shapes.hidden.height)
  const radius = useMotionValue(shapes.hidden.radius)
  const padding = useMotionValue(shapes.hidden.padding)
  const icon = useMotionValue(shapes.hidden.icon)

  const press = useMotionValue(1)

  const shape = useTransform(() => ({
    left: (WINDOW_WIDTH - width.get() * press.get()) / 2,
    width: width.get() * press.get(),
    height: Math.max(0, height.get() * press.get()),
    radius: radius.get(),
  }))
  const clipPath = useTransform(() => {
    const { left, height, radius } = shape.get()
    return `inset(0px ${left}px ${STAGE_HEIGHT - height}px ${left}px round 0px 0px ${radius}px ${radius}px)`
  })
  const iconX = useTransform(() => shape.get().left + padding.get())
  const iconY = useTransform(() => (shape.get().height - icon.get()) / 2)
  const iconScale = useTransform(() => icon.get() / 36)
  const textX = useTransform(() => iconX.get() + icon.get() + 10)
  const textY = useTransform(() => shape.get().height / 2)

  useEffect(() => {
    const target = shapes[view]
    const isGrowing = target.width * target.height > shapes[previousView.current].width * shapes[previousView.current].height
    const springs = view === "hidden" ? hide : isGrowing ? grow : shrink
    previousView.current = view

    const moves = [
      animate(width, target.width, springs.width),
      animate(height, target.height, springs.height),
      animate(radius, target.radius, shrinkSpring),
      animate(padding, target.padding, springs.icon),
      animate(icon, target.icon, springs.icon),
    ]
    return () => moves.forEach((move) => move.stop())
  }, [view])

  useEffect(() => {
    function sendShape() {
      invoke("set_island_shape", shape.get()).catch(console.error)
    }

    sendShape()
    return shape.on("change", sendShape)
  }, [])

  function schedule(steps: [number, View | (() => void) ][]) {
    timers.current.forEach(clearTimeout)
    timers.current = steps.map(([ms, next]) => setTimeout(() => typeof next == "function" ? next() : setView(next), ms))
  }

  function showNext() {
    const next = queue.current.shift()

    if (!next) {
      busy.current = false
      schedule([[0, "logo"], [1200, "hidden"]])
      return
    }

    const isFirst = !busy.current
    busy.current = true
    schedule([[isFirst ? 0 : 75, () => setNotification(next)], [0, "logo"], [500, "notification"], [5500, showNext]])
  }

  function closeNotification() {
    if (view === "notification") {
      showNext()
    } else {
      queue.current = []
      showNext()
    }
  }

  function openNotification() {
    closeNotification()
    if (notification) invoke("open_app", { appId: notification.appId, app: notification.app }).catch(console.error)
  }

  useEffect(() => {
    const unlisten = listen<AppNotification>("notification", (event) => {
      queue.current.push(event.payload)
      if (!busy.current) showNext()
    })
    return () => {
      unlisten.then((stop) => stop())
      schedule([])
    }
  }, [])

  const hasText = view !== "hidden" && view !== "logo"

  function textMotion(delay: number) {
    return {
      initial: false,
      animate: hasText
        ? { opacity: 1, scale: 1, filter: "blur(0px)" }
        : { opacity: 0, scale: 0.9, filter: "blur(5px)" },
      transition: hasText
        ? { duration: 0.22, delay, ease: "easeOut" as const, scale: { type: "spring" as const, visualDuration: 0.38, bounce: 0.3, delay } }
        : { duration: 0.1 },
    } as const
  }

  return (
    <div
      onClick={() => {
        if (view === "notification") openNotification()
        if (view === "logo") schedule([[0, "notification"], [5500, showNext]])
      }}
      onContextMenu={(event) => {
        event.preventDefault()
        closeNotification()
      }}
      onPointerDown={() => animate(press, 0.97, shrinkSpring)}
      onPointerUp={() => animate(press, 1, shrinkSpring)}
      onPointerLeave={() => animate(press, 1, shrinkSpring)}
      className="islandMain relative cursor-pointer overflow-hidden text-white select-none"
      style={{ width: WINDOW_WIDTH, height: STAGE_HEIGHT }}
    >
      <motion.div className="absolute inset-0" style={{ clipPath }}>
        <motion.div
          className="absolute size-9 origin-top-left overflow-hidden rounded-[10px]"
          style={{ x: iconX, y: iconY, scale: iconScale }}
        >
          <AnimatePresence>
            <motion.div
              key={notification?.id}
              className={`absolute inset-0 flex items-center justify-center ${notification?.icon ? "" : "bg-white/15"}`}
              initial={{ opacity: 0, filter: "blur(5px)" }}
              animate={{ opacity: 1, filter: "blur(0px)" }}
              exit={{ opacity: 0, filter: "blur(5px)" }}
              transition={{ duration: 0.25 }}
            >
              {notification?.icon
                ? <img src={notification.icon} alt="" draggable={false} className="size-full object-contain" />
                : <span className="text-lg font-semibold">{notification?.app.charAt(0)}</span>}
            </motion.div>
          </AnimatePresence>
        </motion.div>

        <motion.div className="absolute" style={{ x: textX, y: textY }}>
          <div className={`-translate-y-1/2 leading-tight ${view === "minified" ? "w-27" : "w-63.5"}`}>
            <motion.p {...textMotion(0.07)} className="origin-left truncate text-[13px] font-semibold">
              {notification?.title}
            </motion.p>
            {view !== "minified" && (
              <motion.p {...textMotion(0.105)} className="origin-left truncate text-xs text-white/60">
                {notification?.body}
              </motion.p>
            )}
          </div>
        </motion.div>
      </motion.div>
    </div>
  )
}
