import express from 'express';
import cors from 'cors';
import { db } from 'db/client';
import { authMiddleware } from './middleware';
import jwt from 'jsonwebtoken';


const app = express();

app.use(express.json());
app.use(cors());

app.post("/api/v1/signin", async (req, res) => {
  const { email, password } = req.body ?? {};
  if (typeof email !== "string" || typeof password !== "string" || !email || !password) {
    res.status(400).json({ message: "Email and password are required" });
    return;
  }

  const existing = await db.orm.public.User.where({ email }).first();
  if (existing) {
    res.status(409).json({ message: "Email already registered" });
    return;
  }

  const user = await db.orm.public.User.create({
    email,
    password: await Bun.password.hash(password),
  });

  const token = jwt.sign({ userId: user.id }, process.env.JWT_SECRET as string, { expiresIn: "1h" });

  res.status(201).json({ token });
});

app.get("/api/v1/calendar/:courseId", authMiddleware, async (req, res) => {
  const courseId = req.params.courseId;
  if (typeof courseId !== "string" || !courseId) {
    res.status(400).json({ message: "Invalid course id" });
    return;
  }

  const course = await db.orm.public.Course.where({ id: courseId }).first();
  if (!course) {
    res.status(404).json({ message: "Course not found" });
    return;
  }

  const purchase = await db.orm.public.Purchases
    .where({ userId: req.userId!, courseId })
    .first();
  if (!purchase) {
    res.status(403).json({ message: "You have not purchased this course" });
    return;
  }

  res.json({ id: course.id, calendernotionId: course.calendernotionId });
});


app.listen(3000, () => {
  console.log('Server is running on port 3000');
});