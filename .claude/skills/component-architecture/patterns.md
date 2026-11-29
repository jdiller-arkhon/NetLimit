```tsx
// Primitive with variants, ref as prop (React 19)
import { cva, type VariantProps } from "class-variance-authority";
const button = cva("inline-flex items-center justify-center rounded-md font-medium focus-visible:outline-2", {
  variants: { variant: { primary: "bg-accent text-accent-fg", ghost: "hover:bg-surface-raised" },
              size: { sm: "h-9 px-3", md: "h-11 px-4" } },
  defaultVariants: { variant: "primary", size: "md" } });
type Props = React.ComponentProps<"button"> & VariantProps<typeof button>;
export function Button({ className, variant, size, ...props }: Props) {
  return <button className={cn(button({ variant, size }), className)} {...props} />;
}
```
```tsx
// Server owns data, client leaf owns interaction
export default async function Page() {
  const items = await getItems();
  return <FilterableList items={items} />; // "use client" inside
}
```
URL state: read `searchParams` in the server page; update with `router.replace(`?${params}`)` in the client.
