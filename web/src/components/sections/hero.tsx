import Image from 'next/image'

export const Hero = () => {
  return (
    <section className="relative h-screen overflow-hidden">
      <Image
        src="/gradient.svg"
        alt=""
        fill
        className="right-0 w-1/2 object-cover object-right scale-x-[-1] z-11"
      />
      <Image
        src="/arm.svg"
        alt=""
        width={1000}
        height={1000}
        className="absolute left-[-20rem] object-left scale-x-[-1] h-full w-full"
      />
      <div className="relative z-20 flex h-full items-end justify-between gap-10 p-10">
        <h1 className="text-[5.6rem] leading-[1] tracking-tight">
          Pattern Recognition for <br />
          Artificial Intelligence
        </h1>
        <div className="flex flex-col items-start gap-6">
          <p className="max-w-lg text-lg leading-snug tracking-tight text-white/90">
            Corak Labs builds AI assistants that understand human behavior through pattern recognition.
          </p>
          <button className="h-11 cursor-pointer rounded-full bg-white px-6 text-xl tracking-tight text-black transition hover:bg-white/90">
            Join the waitlist
          </button>
        </div>
      </div>
    </section>
  )
}