import { Application, HttpRequest, type HttpResponse } from '../index.js'

const app = new Application()

app.get('/hello/:name', (req: HttpRequest, resp: HttpResponse): HttpResponse => {
  resp.headers = [{ name: 'Content-Type', value: 'text/plain' }]
  resp.body = `Hello ${req.pathParams.name}`

  console.log('Called hello api')
  return resp
})
app.post('/echo', (req: HttpRequest, res: HttpResponse): HttpResponse => {
  res.headers = [{ name: 'Content-Type', value: 'text/plain' }]
  res.body = req.body

  console.log('Sent ech request')
  return res
})
app.get('/', (req: HttpRequest, resp: HttpResponse): HttpResponse => {
  resp.headers = [{ name: 'Content-Type', value: 'text/plain' }]
  resp.body = `Server is live`

  console.log('First sub called')
  return resp
})

app.start(3000)
