import { z } from "astro/zod";
import type { SchemaContext } from "astro:content";

/** Adds the showcase data that turns a docs page into a release page. */
export const releaseSchema = ({ image }: SchemaContext) =>
  z.object({
    release: z
      .object({
        version: z.string(),
        codename: z.string().optional(),
        date: z.date().optional(),
        headline: z.string(),
        cover: image(),
        coverAlt: z.string(),
        /** Sky color from green (0) to violet (1). */
        violet: z.number().min(0).max(1),
        downloadUrl: z.url().optional(),
        compareUrl: z.url().optional(),
        videoUrl: z.url().optional(),
        /** Credit for a third-party model, shown above the platforms while this version is offered for download. */
        notice: z.object({ title: z.string(), credit: z.string(), maker: z.string(), url: z.url(), text: z.string() }).optional(),
        highlights: z.array(z.object({ title: z.string(), text: z.string(), section: z.string() })),
      })
      .optional(),
  });
